//! The facade's error type. One enum crosses the FFI, so each binding set
//! has one exception type to catch and a kind to switch on. The messages
//! are English diagnostics; user-facing feedback that the shell composes
//! arrives as a finished, localized string instead (ADR-0101).

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum MobileError {
    /// The worker thread is not running: it failed to start, or a job
    /// panicked and took it down. Nothing can be asked of the session
    /// after this.
    #[error("the session worker is not running")]
    SessionUnavailable,
    /// A shell command the session refused (a `save` of an unknown name, an
    /// unsupported language). The message is already localized; the app
    /// shows it as it arrives.
    #[error("{message}")]
    Rejected { message: String },

    /// The store refused an operation.
    #[error("store error: {message}")]
    Store { message: String },

    /// A graph source did not parse or sample.
    #[error("graph error: {message}")]
    Graph { message: String },

    /// A session binding could not cross as JSON, or back.
    #[error("bindings error: {message}")]
    Bindings { message: String },
}
