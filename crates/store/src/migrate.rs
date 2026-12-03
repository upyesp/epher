//! The schema door and the forward-only migration runner (ADR-0102),
//! called by [`crate::FsStore::open`] before any write can happen.

use std::path::{Path, PathBuf};

use crate::schema::{ReadOnly, SCHEMA_VERSION};
use crate::{Storage, StoreError, StoreResult};

/// The Store key the marker lives under. There is one name, not a key and
/// a file name beside it: through [`marker_path`] the key is the root file
/// `version.json` that ADR-0102 names, and the write reuses
/// [`crate::FsStore`]'s atomic write for the same key.
pub(crate) const MARKER_KEY: &str = "version";

/// The marker's path at the Store root: the Store's key-to-file rule, with
/// the one document extension, turns [`MARKER_KEY`] into `version.json`.
/// The read and the write both go through here, so they cannot name
/// different files.
pub(crate) fn marker_path(dir: &Path) -> PathBuf {
    dir.join(MARKER_KEY)
        .with_extension(crate::fs::DOCUMENT_EXTENSION)
}

/// What the marker at a Store root says.
pub(crate) enum Marker {
    /// No marker: schema 1, the released layout (ADR-0102).
    Absent,
    At(u32),
    /// Present but unreadable: the schema cannot be established.
    Unreadable,
}

pub(crate) fn read_marker(dir: &Path) -> Marker {
    match std::fs::read(marker_path(dir)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Marker::Absent,
        Err(_) => Marker::Unreadable,
        Ok(bytes) => match serde_json::from_slice::<u32>(&bytes) {
            Ok(schema) => Marker::At(schema),
            Err(_) => Marker::Unreadable,
        },
    }
}

/// Write the marker once a migration has finished, through the same atomic
/// temp-file-and-rename write as every document. The raw store is used
/// deliberately: the door's read-only state describes the marker being
/// replaced, not permission to replace it.
pub(crate) fn write_marker(dir: &Path, schema: u32) -> StoreResult<()> {
    let store = crate::FsStore::raw(dir.to_path_buf());
    let bytes = serde_json::to_vec(&schema).map_err(|e| StoreError::Serialize(e.to_string()))?;
    store.put(MARKER_KEY, &bytes)
}

/// One forward migration: makes a Store at schema `from` readable as
/// schema `from + 1`. A step must be a no-op when re-run on a Store it has
/// already transformed: the marker is written once, after the last step,
/// so a crash in between re-runs the step on the next open (ADR-0102).
struct Migration {
    from: u32,
    run: fn(&Path) -> StoreResult<()>,
}

/// Every migration this build knows, oldest first. Empty at schema 1: the
/// released layout is the first schema, so no Store is older than this
/// build. The next change to the layout lands here as a step, rather than
/// as another tolerant read (the one-way cost ADR-0097 accepted once).
const MIGRATIONS: &[Migration] = &[];

/// What the door found at the root: the schema this Store carries (the
/// build's after an adoption or a migration, the marker's when newer) and,
/// when it must not be written, why.
pub(crate) struct Door {
    pub(crate) schema: Option<u32>,
    pub(crate) read_only: Option<ReadOnly>,
}

/// The schema door (ADR-0102), called by `FsStore::open` before any write
/// can happen: adopt an unmarked Store as schema 1 without rewriting it,
/// migrate an older one forward, and refuse a newer or unreadable one.
pub(crate) fn prepare(dir: &Path) -> Door {
    let from = match read_marker(dir) {
        Marker::Absent => 1,
        Marker::At(version) => version,
        Marker::Unreadable => return read_only(ReadOnly::Unknown),
    };
    if from > SCHEMA_VERSION {
        return Door {
            schema: Some(from),
            read_only: Some(ReadOnly::Newer {
                store: from,
                supported: SCHEMA_VERSION,
            }),
        };
    }
    if from < SCHEMA_VERSION {
        // A failure leaves the marker where it was and the Store
        // read-only: a migration that could not finish must not be
        // followed by writes that assume it did.
        return match migrate(dir, from, SCHEMA_VERSION) {
            Ok(()) => writable(),
            Err(_) => read_only(ReadOnly::Unknown),
        };
    }
    writable()
}

fn writable() -> Door {
    Door {
        schema: Some(SCHEMA_VERSION),
        read_only: None,
    }
}

fn read_only(reason: ReadOnly) -> Door {
    Door {
        schema: None,
        read_only: Some(reason),
    }
}

/// Bring a Store from `from` up to `target`, then write the marker once.
fn migrate(dir: &Path, from: u32, target: u32) -> StoreResult<()> {
    migrate_with(dir, from, target, MIGRATIONS)
}

/// The runner, with its step table injected so the crash and idempotence
/// rules can be tested without inventing a schema this build does not have.
fn migrate_with(dir: &Path, from: u32, target: u32, steps: &[Migration]) -> StoreResult<()> {
    for version in from..target {
        match steps.iter().find(|step| step.from == version) {
            Some(step) => (step.run)(dir)?,
            // Schema 0 predates the first published layout, so there is
            // no data to transform. Every step from 1 on must exist:
            // stamping the target over untransformed data would make the
            // Store look current to every later binary.
            None if version == 0 => {}
            None => {
                return Err(StoreError::Storage(format!(
                    "no migration from schema {version}"
                )))
            }
        }
    }
    write_marker(dir, target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static CRASH_RUNS: AtomicUsize = AtomicUsize::new(0);
    static EQUAL_RUNS: AtomicUsize = AtomicUsize::new(0);

    fn marker_exists(dir: &Path) -> bool {
        marker_path(dir).exists()
    }

    /// A step's work, written once: writing the same bytes again on the
    /// re-run is what makes the step idempotent.
    fn transform(dir: &Path) -> StoreResult<()> {
        let path = dir.join("setting/kept.json");
        if !path.exists() {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, r#"{"kind":"setting","key":"kept","value":1}"#).unwrap();
        }
        Ok(())
    }

    fn transform_then_crash(dir: &Path) -> StoreResult<()> {
        transform(dir)?;
        CRASH_RUNS.fetch_add(1, Ordering::SeqCst);
        Err(StoreError::Storage(
            "simulated crash before the marker write".into(),
        ))
    }

    fn transform_and_check_marker_is_last(dir: &Path) -> StoreResult<()> {
        // The marker must not exist while any step runs: it is written
        // once, at the end.
        assert!(
            !marker_exists(dir),
            "the marker was written before the last step"
        );
        CRASH_RUNS.fetch_add(1, Ordering::SeqCst);
        transform(dir)
    }

    fn count_equal_step(dir: &Path) -> StoreResult<()> {
        EQUAL_RUNS.fetch_add(1, Ordering::SeqCst);
        transform(dir)
    }

    // ADR-0102: a process that dies between the last step and the marker
    // write re-runs that step on the next open. The first run transforms
    // and fails before the marker; the second runs the same idempotent
    // step again and writes the marker; the work is not duplicated.
    #[test]
    fn a_crash_before_the_marker_re_runs_the_step_harmlessly() {
        let dir = tempfile::tempdir().unwrap();
        CRASH_RUNS.store(0, Ordering::SeqCst);
        let crashing = [Migration {
            from: 1,
            run: transform_then_crash,
        }];
        assert!(migrate_with(dir.path(), 1, 2, &crashing).is_err());
        assert_eq!(CRASH_RUNS.load(Ordering::SeqCst), 1, "the step ran once");
        assert!(!marker_exists(dir.path()), "a failed step writes no marker");
        let kept = dir.path().join("setting/kept.json");
        let after_crash = std::fs::read(&kept).unwrap();

        let working = [Migration {
            from: 1,
            run: transform_and_check_marker_is_last,
        }];
        migrate_with(dir.path(), 1, 2, &working).unwrap();
        assert_eq!(CRASH_RUNS.load(Ordering::SeqCst), 2, "the step re-ran");
        assert_eq!(
            std::fs::read(&kept).unwrap(),
            after_crash,
            "re-running an idempotent step leaves the same bytes"
        );
        assert_eq!(
            std::fs::read(marker_path(dir.path())).unwrap(),
            b"2",
            "the marker is written once, with the target schema"
        );
    }

    // A step this build does not have refuses the migration: the marker
    // is not stamped, so the door opens read-only rather than pretending
    // the data is current.
    #[test]
    fn a_missing_step_is_an_error_and_stamps_no_marker() {
        let dir = tempfile::tempdir().unwrap();
        assert!(migrate_with(dir.path(), 1, 2, &[]).is_err());
        assert!(!marker_exists(dir.path()));
    }

    // ADR-0102 names one file, `version.json`, at the Store root. The
    // write goes through the Store key (`version`, which appends the
    // document extension) and the door reads the same path back, so the
    // key and the file cannot drift apart.
    #[test]
    fn the_marker_key_and_the_marker_file_are_one_name() {
        let dir = tempfile::tempdir().unwrap();
        write_marker(dir.path(), 3).unwrap();
        assert_eq!(
            marker_path(dir.path()),
            dir.path().join("version.json"),
            "the key's file is the file ADR-0102 names"
        );
        assert!(dir.path().join("version.json").is_file());
        match read_marker(dir.path()) {
            Marker::At(3) => {}
            _ => panic!("the door did not read the marker it wrote"),
        }
    }

    // An equal schema runs no step and rewrites nothing, so opening a
    // Store twice is not a rewrite of the user's data.
    #[test]
    fn an_equal_schema_runs_no_step_and_leaves_the_marker() {
        let dir = tempfile::tempdir().unwrap();
        write_marker(dir.path(), 2).unwrap();
        EQUAL_RUNS.store(0, Ordering::SeqCst);
        let steps = [Migration {
            from: 2,
            run: count_equal_step,
        }];
        migrate_with(dir.path(), 2, 2, &steps).unwrap();
        assert_eq!(EQUAL_RUNS.load(Ordering::SeqCst), 0, "no step ran");
        assert_eq!(std::fs::read(marker_path(dir.path())).unwrap(), b"2");
    }
}
