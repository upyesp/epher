//! epher-store, the Storage capability and persisted schema (ADR-0002,
//! ADR-0003). One logical schema as JSON documents; physical backends differ
//! per target, native filesystem (CLI/TUI/desktop), browser storage
//! (web/PWA), and the File System Access bridge for the desktop PWA.
//!
//! Writes are atomic and last-write-wins across co-running frontends.

mod docs;
#[cfg(feature = "fs")]
mod fs;
mod memory;
#[cfg(feature = "fs")]
mod migrate;
pub mod persist;
pub mod schema;
// The watcher is its own feature (ADR-0102): the desktop and the TUI share a
// store with other processes and refresh live, while a phone has exactly one
// participant and runs none; `FsStore` itself needs only `fs`.
#[cfg(feature = "watch")]
pub mod watch;

pub use docs::{ConstantDoc, Doc, DocStore, FunctionDoc, ScriptDoc, SettingDoc};
#[cfg(feature = "fs")]
pub use fs::FsStore;
pub use memory::MemoryStore;
pub use schema::{ReadOnly, SCHEMA_VERSION};

/// A Store operation result.
pub type StoreResult<T> = Result<T, StoreError>;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("storage error: {0}")]
    Storage(String),
    #[error("serialization error: {0}")]
    Serialize(String),
    /// A write refused because the Store opened read-only (ADR-0102): it
    /// is newer than this build, or its schema marker could not be read.
    /// A distinct variant so a frontend can tell "not saved: too new"
    /// from a transient I/O failure, and warn once rather than per save.
    #[error("write refused: the store opened read-only ({0})")]
    ReadOnly(crate::schema::ReadOnly),
}

/// The Storage capability: raw key-value bytes. Backends: native filesystem
/// (CLI/TUI/desktop), OPFS/IndexedDB (web/PWA), FSA bridge (desktop PWA).
pub trait Storage {
    fn get(&self, key: &str) -> StoreResult<Option<Vec<u8>>>;
    fn put(&self, key: &str, value: &[u8]) -> StoreResult<()>;
    fn list(&self, prefix: &str) -> StoreResult<Vec<String>>;
    fn remove(&self, key: &str) -> StoreResult<()>;
}
