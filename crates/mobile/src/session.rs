//! The interactive session an app drives: evaluation, history, the shared
//! binding snapshot, and result display preferences. Every method is a
//! request to the worker that owns the `epher_core::Session` (ADR-0100).

use std::sync::Arc;

use epher_core::{DisplayPrefs, HistoryEntry, Notation, ValueBindings};

use crate::actor::Worker;
use crate::graph::Graph;
use crate::localizer::Localizer;
use crate::shell::{HandledCommand, PreparedCommand, ShellCommand};
use crate::store::Store;
use crate::MobileError;

/// One history row as an app renders it: the expression as typed and the
/// answer as the surface showed it, keeping its leading `= `, `error: ` or
/// `warning: ` (ADR-0097's record, flattened for FFI).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct HistoryRow {
    pub expr: String,
    pub out: Option<String>,
}

/// One session binding: the name and its value as JSON.
///
/// The value stays JSON because `epher_core::Value` is a rich number
/// algebra (exact rationals, decimals, complex numbers, quaternions,
/// lists, matrices) and re-modelling it here would fork the number model
/// on the very boundary ADR-0099 asks to keep at parity. The store
/// already persists the snapshot in this form, so the bytes are the same
/// ones the native frontends write.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Binding {
    pub name: String,
    pub json: String,
}

/// Result notation (ADR-0043), spelled as the settings document spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ResultNotation {
    Auto,
    Scientific,
    Engineering,
}

/// Result rendering preferences (ADR-0043): exact fractions, notation, and
/// digit separators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct DisplayPreferences {
    pub exact_fractions: bool,
    pub notation: ResultNotation,
    pub separators: bool,
}

impl From<Notation> for ResultNotation {
    fn from(notation: Notation) -> Self {
        match notation {
            Notation::Auto => Self::Auto,
            Notation::Scientific => Self::Scientific,
            Notation::Engineering => Self::Engineering,
        }
    }
}

impl From<ResultNotation> for Notation {
    fn from(notation: ResultNotation) -> Self {
        match notation {
            ResultNotation::Auto => Notation::Auto,
            ResultNotation::Scientific => Notation::Scientific,
            ResultNotation::Engineering => Notation::Engineering,
        }
    }
}

impl From<DisplayPrefs> for DisplayPreferences {
    fn from(prefs: DisplayPrefs) -> Self {
        Self {
            exact_fractions: prefs.exact_fractions,
            notation: prefs.notation.into(),
            separators: prefs.separators,
        }
    }
}

impl From<DisplayPreferences> for DisplayPrefs {
    fn from(prefs: DisplayPreferences) -> Self {
        Self {
            exact_fractions: prefs.exact_fractions,
            notation: prefs.notation.into(),
            separators: prefs.separators,
        }
    }
}

impl From<&HistoryEntry> for HistoryRow {
    fn from(entry: &HistoryEntry) -> Self {
        Self {
            expr: entry.expr.clone(),
            out: entry.out.clone(),
        }
    }
}

impl From<&HistoryRow> for HistoryEntry {
    fn from(row: &HistoryRow) -> Self {
        Self {
            expr: row.expr.clone(),
            out: row.out.clone(),
        }
    }
}

/// An interactive session.
#[derive(uniffi::Object)]
pub struct Session {
    worker: Worker<epher_core::Session>,
}

#[uniffi::export]
impl Session {
    /// Start a session on its own worker thread (ADR-0100).
    #[uniffi::constructor]
    pub fn new() -> Result<Arc<Self>, MobileError> {
        Ok(Arc::new(Self {
            worker: Worker::spawn("epher-session", epher_core::Session::new)?,
        }))
    }

    /// Submit one line: evaluate it, record it in history, and return the
    /// display string (`= value`, `error: ...`, or empty for a line that
    /// produced no value, like a bare `def`).
    pub fn submit(&self, line: String) -> Result<String, MobileError> {
        self.worker.call(move |session| session.submit(&line))
    }

    /// Submit one line without recording it: the door the store uses to
    /// replay saved functions, constants and scripts at startup.
    pub fn submit_quiet(&self, line: String) -> Result<String, MobileError> {
        self.worker.call(move |session| session.submit_quiet(&line))
    }

    /// The history, oldest first.
    pub fn history(&self) -> Result<Vec<HistoryRow>, MobileError> {
        self.worker
            .call(|session| session.history().iter().map(HistoryRow::from).collect())
    }

    /// Replace the history, e.g. with the store's rows at startup. The
    /// core's load door accepts rows written before ADR-0097 as well.
    pub fn restore_history(&self, history: Vec<HistoryRow>) -> Result<(), MobileError> {
        self.worker.call(move |session| {
            session.restore_history(history.iter().map(HistoryEntry::from));
        })
    }

    /// Empty the transcript; definitions and constants stay.
    pub fn clear_history(&self) -> Result<(), MobileError> {
        self.worker.call(|session| session.clear_history())
    }

    /// Forget definitions, constants, sources and the generator state;
    /// the history is kept (ADR-0012 amendment).
    pub fn reset(&self) -> Result<(), MobileError> {
        self.worker.call(|session| session.reset())
    }

    /// The last line submitted, for `save script`.
    pub fn last_line(&self) -> Result<Option<String>, MobileError> {
        self.worker
            .call(|session| session.last_line().map(str::to_string))
    }

    /// The session's value bindings (user assignments plus `ans`), sorted
    /// by name so the list is stable across calls.
    pub fn bindings(&self) -> Result<Vec<Binding>, MobileError> {
        self.worker
            .call(|session| bindings_to_rows(session.bindings()))?
    }

    /// Restore bindings saved by `bindings` (the shared snapshot the
    /// native frontends keep in the store). Reserved unit names are
    /// dropped by core, exactly as on the desktop.
    pub fn restore_bindings(&self, bindings: Vec<Binding>) -> Result<(), MobileError> {
        let restored = rows_to_bindings(bindings)?;
        self.worker
            .call(move |session| session.restore_bindings(&restored))
    }

    /// The result rendering preferences (ADR-0043).
    pub fn display(&self) -> Result<DisplayPreferences, MobileError> {
        self.worker.call(|session| session.display().into())
    }

    /// Set the result rendering preferences.
    pub fn set_display(&self, preferences: DisplayPreferences) -> Result<(), MobileError> {
        self.worker
            .call(move |session| session.set_display(preferences.into()))
    }

    /// Resolve a shell command against the session: validation and source
    /// lookups, the door `save` finds a function or constant through. The
    /// error is the localized reason to show, not a diagnostic.
    pub fn prepare(
        &self,
        command: ShellCommand,
        localizer: Arc<Localizer>,
    ) -> Result<PreparedCommand, MobileError> {
        let command = command.into();
        self.worker.call(move |session| {
            // The bundle is built here, on the thread that composes the
            // answer, and dropped with the call: it is `!Send`, so it
            // cannot have travelled in the request.
            let localizer = localizer.build();
            epher_shell::prepare(&command, session, &localizer)
                .map(PreparedCommand::from)
                .map_err(|message| MobileError::Rejected { message })
        })?
    }

    /// Prepare, persist and answer a command, the policy the native shells
    /// share (ADR-0010): `save` writes the document, `language` and `theme`
    /// write their settings, `reset` and `clear history` mutate the session
    /// and touch no store. The app shows the returned message as it is.
    pub fn run_command(
        &self,
        command: ShellCommand,
        store: Arc<Store>,
        localizer: Arc<Localizer>,
    ) -> Result<HandledCommand, MobileError> {
        let command = command.into();
        self.worker.call(move |session| {
            let localizer = localizer.build();
            let handled =
                store.with_doc(|doc| epher_shell::run_command(&command, session, doc, &localizer));
            HandledCommand::from(handled)
        })
    }

    /// Sample `graph` sources against this session and return the drawable
    /// curves. Each source is the text after `graph `; `points` is the
    /// sample count per curve, and zero means the TUI's default.
    ///
    /// Sampling runs in a child of the session environment, the core's
    /// rule, so user constants and functions plot while a plain interactive
    /// variable does not; the web and the TUI behave the same way.
    pub fn graph(&self, sources: Vec<String>, points: u32) -> Result<Arc<Graph>, MobileError> {
        self.worker
            .call(move |session| Graph::sample(&sources, points, session.env()).map(Arc::new))?
    }
}

/// Serialise a binding snapshot for the FFI, sorted by name.
pub(crate) fn bindings_to_rows(bindings: &ValueBindings) -> Result<Vec<Binding>, MobileError> {
    let mut out = Vec::with_capacity(bindings.len());
    for (name, value) in bindings {
        let json = serde_json::to_string(value).map_err(|e| MobileError::Bindings {
            message: format!("{name}: {e}"),
        })?;
        out.push(Binding {
            name: name.clone(),
            json,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// Read a binding snapshot back into the core's map.
pub(crate) fn rows_to_bindings(rows: Vec<Binding>) -> Result<ValueBindings, MobileError> {
    let mut restored = ValueBindings::new();
    for binding in rows {
        let value = serde_json::from_str(&binding.json).map_err(|e| MobileError::Bindings {
            message: format!("{}: {e}", binding.name),
        })?;
        restored.insert(binding.name, value);
    }
    Ok(restored)
}
