//! The shell kernel over the FFI (ADR-0010, ADR-0101).
//!
//! `classify` and `message` are pure and exported as module functions, the
//! shape the CLI, TUI and web call; `prepare` and `run_command` need the
//! session, so they are methods on [`crate::Session`]. The command policy
//! is not re-spelled here: every function forwards to `epher_shell`, so a
//! new command reaches the phones in the release that adds it (ADR-0099).

use std::sync::Arc;

use epher_shell::{Command, Handled, Prepared};

use crate::localizer::Localizer;

/// A shell command named by an input line.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum ShellCommand {
    /// `save name`: save the named function or constant.
    Save {
        name: String,
    },
    SaveScript {
        name: String,
    },
    Language {
        code: String,
    },
    /// `theme light|dark|night`: the UI theme (ADR-0017).
    Theme {
        name: String,
    },
    /// `table <expr> ...`: a table of values (ADR-0014).
    Table {
        source: String,
    },
    /// `reset`: start the session over, keeping history.
    Reset,
    /// `clear history`: empty the transcript, keeping definitions.
    ClearHistory,
}

/// A command resolved against the session, ready to persist.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum PreparedCommand {
    SaveFunction {
        name: String,
        source: String,
    },
    SaveConstant {
        name: String,
        source: String,
    },
    SaveScript {
        name: String,
        source: String,
    },
    Language {
        code: String,
    },
    Theme {
        name: String,
    },
    /// A preformatted table (monospace text, one row per line).
    Table {
        text: String,
    },
}

/// The outcome of a command the facade handled: the message to show, plus
/// the new language or theme preference when the command changed one (the
/// app re-resolves its localizer or palette). `error` marks a diagnostic
/// (the CLI prints those to stderr, ADR-0013).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct HandledCommand {
    pub message: String,
    pub error: bool,
    pub language: Option<String>,
    pub theme: Option<String>,
}

impl From<Command> for ShellCommand {
    fn from(command: Command) -> Self {
        match command {
            Command::Save { name } => Self::Save { name },
            Command::SaveScript { name } => Self::SaveScript { name },
            Command::Language { code } => Self::Language { code },
            Command::Theme { name } => Self::Theme { name },
            Command::Table { source } => Self::Table { source },
            Command::Reset => Self::Reset,
            Command::ClearHistory => Self::ClearHistory,
        }
    }
}

impl From<ShellCommand> for Command {
    fn from(command: ShellCommand) -> Self {
        match command {
            ShellCommand::Save { name } => Command::Save { name },
            ShellCommand::SaveScript { name } => Command::SaveScript { name },
            ShellCommand::Language { code } => Command::Language { code },
            ShellCommand::Theme { name } => Command::Theme { name },
            ShellCommand::Table { source } => Command::Table { source },
            ShellCommand::Reset => Command::Reset,
            ShellCommand::ClearHistory => Command::ClearHistory,
        }
    }
}

impl From<Prepared> for PreparedCommand {
    fn from(prepared: Prepared) -> Self {
        match prepared {
            Prepared::SaveFunction { name, source } => Self::SaveFunction { name, source },
            Prepared::SaveConstant { name, source } => Self::SaveConstant { name, source },
            Prepared::SaveScript { name, source } => Self::SaveScript { name, source },
            Prepared::Language { code } => Self::Language { code },
            Prepared::Theme { name } => Self::Theme { name },
            Prepared::Table { text } => Self::Table { text },
        }
    }
}

impl From<PreparedCommand> for Prepared {
    fn from(prepared: PreparedCommand) -> Self {
        match prepared {
            PreparedCommand::SaveFunction { name, source } => Self::SaveFunction { name, source },
            PreparedCommand::SaveConstant { name, source } => Self::SaveConstant { name, source },
            PreparedCommand::SaveScript { name, source } => Self::SaveScript { name, source },
            PreparedCommand::Language { code } => Self::Language { code },
            PreparedCommand::Theme { name } => Self::Theme { name },
            PreparedCommand::Table { text } => Self::Table { text },
        }
    }
}

impl From<Handled> for HandledCommand {
    fn from(handled: Handled) -> Self {
        Self {
            message: handled.message,
            error: handled.error,
            language: handled.language,
            theme: handled.theme,
        }
    }
}

/// Recognise a shell command in an input line; `None` means the line is an
/// evaluation.
#[uniffi::export]
pub fn classify(line: String) -> Option<ShellCommand> {
    epher_shell::classify(&line).map(ShellCommand::from)
}

/// The localized success message for a prepared command, a finished string
/// (ADR-0101).
///
/// Fluent wraps interpolated values in bidi isolates (U+2068/U+2069). The
/// terminal frontends strip them with `epher_shell::plain`; the apps keep
/// them, because their text stacks implement the Unicode bidi algorithm
/// the way the web does, and Arabic needs the isolates to keep a Latin
/// identifier inside a right-to-left sentence in place.
#[uniffi::export]
pub fn message(prepared: PreparedCommand, localizer: Arc<Localizer>) -> String {
    let prepared = prepared.into();
    epher_shell::message(&prepared, &localizer.build())
}
