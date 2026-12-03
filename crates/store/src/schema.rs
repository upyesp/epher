//! The Store's schema number and the reasons it can open read-only
//! (ADR-0102); the door itself lives in `crate::migrate`.
//!
//! The schema marker is `version.json` at the Store root, a JSON number.
//! An unmarked Store is schema 1, the layout as it stands (the four kinds,
//! the settings documents, ADR-0097's history). It lives at the root, not
//! in a `<kind>` directory, so every document listing is untouched.
//!
//! Migrations are forward only and run at open, before any write. The
//! marker is written once, after the last step, so a process that dies
//! between a step and the marker re-runs that step on the next open; every
//! step is therefore a no-op on a Store it has already transformed.

use std::fmt;

/// The schema this build writes and understands.
pub const SCHEMA_VERSION: u32 = 1;

/// Why a Store opened read-only. This extends ADR-0010's 2026-11-27
/// unreadable-store rule from a file the frontend cannot parse to a Store
/// this binary cannot understand: reads still work, so a newer Store's
/// contents stay visible, but nothing is written over data written by a
/// build that knows more than this one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadOnly {
    /// The marker names a schema newer than this build's.
    Newer { store: u32, supported: u32 },
    /// The marker could not be read or parsed, or an older Store could not
    /// be migrated, so the schema cannot be established. Trusting it could
    /// overwrite a newer binary's data, so it is treated like a newer
    /// Store rather than assumed to be the oldest.
    Unknown,
}

impl fmt::Display for ReadOnly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadOnly::Newer { store, supported } => write!(
                f,
                "the store is schema {store}, newer than this build's schema {supported}"
            ),
            ReadOnly::Unknown => write!(f, "the store's schema could not be established"),
        }
    }
}
