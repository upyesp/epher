//! The Store's document surface over the FFI (ADR-0002, ADR-0102).
//!
//! The apps persist the same schema as every other Native Store: history,
//! the shared binding snapshot, saved functions, constants and scripts,
//! and the settings the toolbar writes. The files, the JSON layout and the
//! atomic write belong to `epher_store`; this object only carries the
//! caller's root and forwards.
//!
//! # The root is the caller's
//!
//! A phone has no `EPHER_STORE_DIR` and no `$HOME`, so
//! `epher_store::persist::default_store_dir` is never called here: the app
//! supplies its platform application-support directory to
//! [`Store::open_root`].
//!
//! # One backend type, chosen at open
//!
//! `DocStore<S>` is generic over its storage, and `Storage` is a trait,
//! so the facade erases the choice in [`AnyStore`] instead of carrying an
//! enum through every method: a `Store` opened from a root wraps
//! `FsStore`, the in-memory one wraps `MemoryStore`, and the persistence
//! calls are the same code either way. `epher_store`'s `fs` feature is
//! `FsStore` alone after the #308 split, so the `notify` watcher is not in
//! the dependency graph at all: a phone has exactly one participant and
//! none to watch for (ADR-0102).
//!
//! Opening a root runs the schema door in `epher_store`: forward-only
//! migrations before any write, and a Store newer than this build opens
//! read-only with one warning. The warning's text is composed by the
//! store and handed over at open, so the app can show it once.

use std::sync::{Arc, Mutex, MutexGuard};

use epher_store::persist;
use epher_store::{DocStore, FsStore, MemoryStore, ReadOnly, Storage, StoreResult};

use crate::localizer::Localizer;
use crate::session::{bindings_to_rows, rows_to_bindings, Binding, DisplayPreferences, HistoryRow};
use crate::MobileError;

/// The documents the apps persist. Opening a Store is the first thing an
/// app does; every method takes the store's lock, because one type serves
/// both backends and the in-memory `Storage` is not `Sync`.
#[derive(uniffi::Object)]
pub struct Store {
    documents: Mutex<DocStore<AnyStore>>,
    /// The schema the Store carries, as established at open.
    schema: Option<u32>,
    /// Why the Store opened read-only, absent when it is writable. The
    /// reason is typed (ADR-0102); `read_only_warning` composes the one
    /// sentence the app shows, through the caller's Localizer.
    read_only: Option<ReadOnly>,
}

/// The backend chosen at open, hidden behind one `Storage` impl so
/// `DocStore` has a single concrete type in this crate.
pub(crate) struct AnyStore(Box<dyn Storage + Send>);

impl Storage for AnyStore {
    fn get(&self, key: &str) -> StoreResult<Option<Vec<u8>>> {
        self.0.get(key)
    }

    fn put(&self, key: &str, value: &[u8]) -> StoreResult<()> {
        self.0.put(key, value)
    }

    fn list(&self, prefix: &str) -> StoreResult<Vec<String>> {
        self.0.list(prefix)
    }

    fn remove(&self, key: &str) -> StoreResult<()> {
        self.0.remove(key)
    }
}

#[uniffi::export]
impl Store {
    /// Open the Store rooted at `root`, the app's platform
    /// application-support directory (ADR-0102). The directory is created
    /// by the first write; the schema door has already run when this
    /// returns, and `read_only_warning` says whether reads are all it
    /// allows.
    #[uniffi::constructor]
    pub fn open_root(root: String) -> Arc<Self> {
        let files = FsStore::open(root);
        let schema = files.schema_version();
        let read_only = files.read_only();
        Self::with_storage(AnyStore(Box::new(files)), schema, read_only)
    }

    /// A Store held in memory for this process only. The test backend and
    /// the fallback when the app has no writable root yet; nothing
    /// survives a restart through it.
    #[uniffi::constructor]
    pub fn open_in_memory() -> Arc<Self> {
        Self::with_storage(
            AnyStore(Box::new(MemoryStore::default())),
            Some(epher_store::SCHEMA_VERSION),
            None,
        )
    }

    /// The schema the Store carries, as established at open: the build's
    /// after an adoption or a migration, the marker's when it is newer,
    /// and absent when the marker could not be read.
    pub fn schema_version(&self) -> Option<u32> {
        self.schema
    }

    /// The one warning to show when the Store opened read-only, for the
    /// app to display once at launch (ADR-0102). The sentence is composed
    /// here from the catalogs (ADR-0008, ADR-0101 class 2), so the app
    /// receives a finished string in its language; absent on a writable
    /// Store.
    pub fn read_only_warning(&self, localizer: Arc<Localizer>) -> Option<String> {
        self.read_only
            .map(|reason| epher_shell::read_only_warning(reason, &localizer.build()))
    }

    /// The stored history, oldest first.
    pub fn history(&self) -> Result<Vec<HistoryRow>, MobileError> {
        let entries = self.read(persist::history)?;
        Ok(entries.iter().map(HistoryRow::from).collect())
    }

    /// Write the history. A row written before ADR-0097 reads back through
    /// the core's legacy door, and the next write stores records.
    pub fn save_history(&self, history: Vec<HistoryRow>) -> Result<(), MobileError> {
        let entries: Vec<epher_core::HistoryEntry> =
            history.iter().map(epher_core::HistoryEntry::from).collect();
        self.write(|doc| persist::save_history(doc, &entries))
    }

    /// The saved lines to replay at startup, in load order: functions,
    /// then constants, then scripts (the recipe `persist::load_session`
    /// applies natively). Feed each to `Session::submit_quiet`.
    pub fn replay_lines(&self) -> Result<Vec<String>, MobileError> {
        self.read(persist::replay_lines)
    }

    /// The shared binding snapshot, absent on a fresh store.
    pub fn bindings(&self) -> Result<Option<Vec<Binding>>, MobileError> {
        match self.read(persist::session_bindings)? {
            Some(bindings) => Ok(Some(bindings_to_rows(&bindings)?)),
            None => Ok(None),
        }
    }

    /// Write the shared binding snapshot (`Session::bindings`).
    pub fn save_bindings(&self, bindings: Vec<Binding>) -> Result<(), MobileError> {
        let bindings = rows_to_bindings(bindings)?;
        self.write(|doc| persist::save_session(doc, &bindings))
    }

    /// The stored `language` preference, when one was set.
    pub fn language(&self) -> Result<Option<String>, MobileError> {
        self.read(persist::load_language)
    }

    /// Store the `language` preference (ADR-0008).
    pub fn save_language(&self, code: String) -> Result<(), MobileError> {
        self.write(|doc| persist::save_language(doc, &code))
    }

    /// The stored theme name, when one was set (ADR-0017).
    pub fn theme(&self) -> Result<Option<String>, MobileError> {
        self.read(persist::load_theme)
    }

    /// Store the theme name.
    pub fn save_theme(&self, name: String) -> Result<(), MobileError> {
        self.write(|doc| persist::save_theme(doc, &name))
    }

    /// The stored result rendering preferences, defaults where a setting
    /// was never saved. Reading never fails: a malformed setting reads as
    /// unsaved, the one door every frontend uses.
    pub fn display_preferences(&self) -> DisplayPreferences {
        self.with_doc(|doc| persist::load_display_prefs(doc).into())
    }

    /// Write the result rendering preferences.
    pub fn save_display_preferences(
        &self,
        preferences: DisplayPreferences,
    ) -> Result<(), MobileError> {
        let notation: epher_core::Notation = preferences.notation.into();
        self.write(|doc| {
            persist::save_exact(doc, preferences.exact_fractions)?;
            persist::save_format(doc, notation.setting_name())?;
            persist::save_separators(doc, preferences.separators)
        })
    }

    /// Save a user-defined function by its `def` source.
    pub fn save_function(&self, name: String, source: String) -> Result<(), MobileError> {
        self.write(|doc| persist::save_function(doc, &name, &source))
    }

    /// Save a user-defined constant by its `const` source (ADR-0012).
    pub fn save_constant(&self, name: String, source: String) -> Result<(), MobileError> {
        self.write(|doc| persist::save_constant(doc, &name, &source))
    }

    /// Save a multi-statement script by its source text.
    pub fn save_script(&self, name: String, source: String) -> Result<(), MobileError> {
        self.write(|doc| persist::save_script(doc, &name, &source))
    }
}

impl Store {
    fn with_storage(storage: AnyStore, schema: Option<u32>, read_only: Option<ReadOnly>) -> Arc<Self> {
        Arc::new(Self {
            documents: Mutex::new(DocStore::new(storage)),
            schema,
            read_only,
        })
    }

    /// Run `f` against the document store, for the shell kernel's
    /// `run_command`. One lock per command, held while it persists.
    pub(crate) fn with_doc<R>(&self, f: impl FnOnce(&DocStore<AnyStore>) -> R) -> R {
        let documents = self.lock();
        f(&documents)
    }

    fn read<R>(
        &self,
        f: impl FnOnce(&DocStore<AnyStore>) -> StoreResult<R>,
    ) -> Result<R, MobileError> {
        self.with_doc(f).map_err(store_error)
    }

    fn write(
        &self,
        f: impl FnOnce(&DocStore<AnyStore>) -> StoreResult<()>,
    ) -> Result<(), MobileError> {
        self.read(f)
    }

    fn lock(&self) -> MutexGuard<'_, DocStore<AnyStore>> {
        // A poisoned lock means a panic while the documents were borrowed;
        // the documents are still sound, so the guard is recovered.
        self.documents
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }
}

fn store_error(error: epher_store::StoreError) -> MobileError {
    MobileError::Store {
        message: error.to_string(),
    }
}
