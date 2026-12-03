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
//! supplies its platform application-support directory when it opens the
//! store.
//!
//! # Why the backend is one variant today
//!
//! `epher_store`'s `fs` feature still couples `FsStore` to the `notify`
//! watcher (`fs = ["dep:notify"]`), and a phone runs no watcher: there is
//! no second participant to publish to (ADR-0102). The facade therefore
//! builds without `fs`, and the only backend that compiles is the
//! in-memory one. The feature split and the schema-version door land in
//! #308; `Backend` gains its filesystem variant then and `Store::open`
//! (root included) joins, with the methods here unchanged. Opening a root
//! before that split would either drag `notify` into both apps or fork
//! `FsStore` into the facade, and ADR-0100 rules out both.

use std::sync::{Arc, Mutex, MutexGuard};

use epher_store::persist;
use epher_store::{DocStore, MemoryStore};

use crate::session::{bindings_to_rows, rows_to_bindings, Binding, DisplayPreferences, HistoryRow};
use crate::MobileError;

/// The documents the apps persist. Opening a Store is the first thing an
/// app does; every method is a request into the locked backend because the
/// in-memory `Storage` is not `Sync`.
#[derive(uniffi::Object)]
pub struct Store {
    backend: Mutex<Backend>,
}

/// The physical backend behind the schema. One variant today; the
/// filesystem variant arrives with the #308 feature split.
enum Backend {
    Memory(DocStore<MemoryStore>),
}

#[uniffi::export]
impl Store {
    /// A Store held in memory for this process only. The first-run and
    /// test backend; nothing on a phone survives a restart through it.
    #[uniffi::constructor]
    pub fn open_in_memory() -> Arc<Self> {
        Arc::new(Self {
            backend: Mutex::new(Backend::Memory(DocStore::new(MemoryStore::default()))),
        })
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
    /// Run `f` against the document store, for the shell kernel's
    /// `run_command`. One lock per command, held while it persists.
    pub(crate) fn with_doc<R>(&self, f: impl FnOnce(&DocStore<MemoryStore>) -> R) -> R {
        let backend = self.lock();
        match &*backend {
            Backend::Memory(doc) => f(doc),
        }
    }

    fn read<R>(
        &self,
        f: impl FnOnce(&DocStore<MemoryStore>) -> epher_store::StoreResult<R>,
    ) -> Result<R, MobileError> {
        self.with_doc(f).map_err(store_error)
    }

    fn write(
        &self,
        f: impl FnOnce(&DocStore<MemoryStore>) -> epher_store::StoreResult<()>,
    ) -> Result<(), MobileError> {
        self.read(f)
    }

    fn lock(&self) -> MutexGuard<'_, Backend> {
        // A poisoned lock means a panic while the backend was borrowed; the
        // documents are still sound, so the guard is recovered.
        self.backend
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }
}

fn store_error(error: epher_store::StoreError) -> MobileError {
    MobileError::Store {
        message: error.to_string(),
    }
}
