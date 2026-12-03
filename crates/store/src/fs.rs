use std::fs;
use std::path::{Path, PathBuf};

use crate::migrate;
use crate::schema::ReadOnly;
use crate::{Storage, StoreError, StoreResult};

/// Filesystem-backed [`Storage`] for native frontends (CLI/TUI/desktop/mobile),
/// one human-readable JSON file per key under `dir` (ADR-0002). Writes are
/// atomic (temp file + rename), so concurrent writers don't tear documents.
#[derive(Debug, Clone)]
pub struct FsStore {
    dir: PathBuf,
    /// The schema this Store carries, established by [`Self::open`]: the
    /// build's after an adoption or a migration, the marker's when newer,
    /// and `None` when the marker could not be read.
    schema: Option<u32>,
    /// Set when the door refused the schema (ADR-0102): every write is
    /// refused with [`StoreError::ReadOnly`] while reads keep working.
    read_only: Option<ReadOnly>,
}

impl FsStore {
    /// The one door every native frontend opens its Store through
    /// (ADR-0102): read the schema marker at the root, adopt an unmarked
    /// Store as schema 1, migrate an older one forward, and come up
    /// read-only when it is newer than this build.
    ///
    /// The root is the caller's: the CLI/TUI/desktop pass
    /// `default_store_dir`, a phone passes its application-support
    /// directory. Nothing here reaches for an environment variable or a
    /// home directory (ADR-0102).
    pub fn open(dir: impl Into<PathBuf>) -> Self {
        let dir = dir.into();
        // The door (ADR-0102): read the marker, adopt schema 1 in place,
        // migrate forward, or come up read-only. It runs before this
        // constructor returns, so no write can precede it.
        let door = migrate::prepare(&dir);
        Self {
            dir,
            schema: door.schema,
            read_only: door.read_only,
        }
    }

    /// The Store without the schema door: the migration runner and tests
    /// build one to read or write the marker itself.
    pub(crate) fn raw(dir: PathBuf) -> Self {
        Self {
            dir,
            schema: Some(crate::schema::SCHEMA_VERSION),
            read_only: None,
        }
    }

    /// The schema this Store carries, as established at open: the
    /// build's after an adoption or a migration, the marker's when it is
    /// newer, and `None` when the marker could not be read.
    pub fn schema_version(&self) -> Option<u32> {
        self.schema
    }

    /// Whether the Store opened read-only: reads work, every write is
    /// refused with [`StoreError::ReadOnly`] (ADR-0102).
    pub fn is_read_only(&self) -> bool {
        self.read_only.is_some()
    }

    /// Why the Store is read-only, for a frontend that wants to say more
    /// than the one warning text.
    pub fn read_only(&self) -> Option<ReadOnly> {
        self.read_only
    }

    /// The one warning a frontend prints when the Store opened read-only
    /// (ADR-0102): the caller prints it once at startup, not per refused
    /// save.
    pub fn read_only_warning(&self) -> Option<String> {
        self.read_only.map(|reason| match reason {
            ReadOnly::Newer { store, supported } => format!(
                "the saved data is schema {store}, newer than this build of epher \
                 (schema {supported}), so it opened read-only and nothing will be \
                 saved; install a newer epher to save changes"
            ),
            ReadOnly::Unknown => "the saved data's schema could not be established \
                 (version.json is unreadable, or a migration failed), so it opened \
                 read-only and nothing will be saved; repair the store or install a \
                 newer epher to save again"
                .to_string(),
        })
    }

    /// The read-only gate in front of every write (ADR-0102).
    fn guard_write(&self) -> StoreResult<()> {
        match self.read_only {
            Some(reason) => Err(StoreError::ReadOnly(reason)),
            None => Ok(()),
        }
    }

    fn path_for(&self, key: &str) -> StoreResult<PathBuf> {
        // keys are "kind/name", map to a relative path with sanitized segments
        let mut path = self.dir.clone();
        for segment in key.split('/') {
            let sanitized: String = segment
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            if sanitized.is_empty() || sanitized == "." || sanitized == ".." {
                return Err(StoreError::Storage(format!(
                    "invalid key segment: {segment:?}"
                )));
            }
            path.push(sanitized);
        }
        Ok(path.with_extension("json"))
    }
}

impl Storage for FsStore {
    fn get(&self, key: &str) -> StoreResult<Option<Vec<u8>>> {
        let path = self.path_for(key)?;
        match fs::read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(StoreError::Storage(e.to_string())),
        }
    }

    fn put(&self, key: &str, value: &[u8]) -> StoreResult<()> {
        self.guard_write()?;
        let path = self.path_for(key)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| StoreError::Storage(e.to_string()))?;
        }
        // atomic write: temp file, then rename (last-write-wins)
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, value).map_err(|e| StoreError::Storage(e.to_string()))?;
        fs::rename(&tmp, &path).map_err(|e| StoreError::Storage(e.to_string()))?;
        Ok(())
    }

    fn list(&self, prefix: &str) -> StoreResult<Vec<String>> {
        let mut out = Vec::new();
        // documents are one kind-directory deep: dir/<kind>/<name>.json
        if let Ok(kinds) = fs::read_dir(&self.dir) {
            for kind_entry in kinds.flatten() {
                let kind_dir = kind_entry.path();
                if kind_dir.is_dir() {
                    let kind = kind_dir
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    if let Ok(files) = fs::read_dir(&kind_dir) {
                        for file in files.flatten() {
                            let fp = file.path();
                            if fp.extension().map(|e| e == "json").unwrap_or(false) {
                                if let Some(stem) = fp.file_stem() {
                                    let key = format!("{kind}/{}", stem.to_string_lossy());
                                    if key.starts_with(prefix) {
                                        out.push(key);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        out.sort();
        Ok(out)
    }

    fn remove(&self, key: &str) -> StoreResult<()> {
        self.guard_write()?;
        let path = self.path_for(key)?;
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(StoreError::Storage(e.to_string())),
        }
    }
}

#[allow(dead_code)]
fn _assert_path(_: &Path) {}
