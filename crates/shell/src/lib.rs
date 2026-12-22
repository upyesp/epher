//! epher-shell, the interactive-shell kernel shared by the CLI, TUI, and web
//! frontends (ADR-0010).
//!
//! One policy for shell commands: [`classify`] recognizes `save`,
//! `save script`, and `language` lines; [`prepare`] resolves them against
//! the session (validation and source lookups, `save name` finds functions
//! and constants); [`run_command`] additionally persists through the store
//! for native shells. The webview reuses classify/prepare and persists
//! through its IPC bridge instead. The history walk (ADR-0093) is the
//! other shared policy: the TUI and the web entry recall earlier lines
//! with the arrow keys through the same [`history::history_step`].

pub mod history;
pub mod plots;

pub use history::{history_step, HistoryStep};

use epher_core::{KeyedMessage, Session};
use epher_i18n::Localizer;
use epher_store::persist;
use epher_store::{DocStore, Storage};

/// A shell command recognized in an input line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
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
    /// `table <expr> [from a to b] [points n]`: a table of values (ADR-0014).
    Table {
        source: String,
    },
    /// `reset`: start the session over (ADR-0012 amendment). The
    /// definitions, sources, and generator state are forgotten; the
    /// history (the transcript) is kept. The escape hatch the
    /// definition errors name.
    Reset,
    /// `clear history` (ADR-0096): empty the session's history and
    /// persist the empty list, the clear-history control every frontend
    /// has, spelled as a command so the REPL has it too. The definitions
    /// and constants stay: `reset` forgets those and keeps history, the
    /// two names are the pair they read as.
    ClearHistory,
}

/// A command resolved against the session, ready to persist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prepared {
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
    /// A preformatted table of values (monospace text, one row per line).
    Table {
        text: String,
    },
}

/// Split a run of input into its statement texts the way the tokenizer
/// sees separators, for frontends that evaluate statement by statement
/// (the CLI one-shot and the web entry): `;` splits only outside string
/// literals and comments, and a newline ends a statement everywhere
/// except inside a `/* ... */` block comment, whose newlines are comment
/// text (ADR-0040: a whole script parses at once in the one-shot
/// expression). A string (no escape sequences) cannot legally span
/// lines, so a newline there ends its statement and the parser reports
/// the unterminated literal. Comments and quotes stay in the returned
/// texts; the parser strips comments when it parses each statement.
/// Returns trimmed, non-empty pieces, so a line that is only a comment
/// or only `;` separators yields nothing.
pub fn split_statements(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let mut pieces = Vec::new();
    let mut start = 0usize;
    let mut in_str = false;
    let mut in_block = false;
    // A `def name(...) do` block body (ADR-0064): its `;` and newlines
    // belong to the block, so no piece may split inside it. `do` opens
    // only after a `def` (a while/for body keeps its one-statement
    // shape), and every `end` at a word boundary closes one level.
    let mut block_depth = 0usize;
    let mut pending_def = false;
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i];
        if c == b'\n' {
            if !in_block && block_depth == 0 {
                push_piece(&mut pieces, text, start, i);
                start = i + 1;
                in_str = false;
            }
            i += 1;
        } else if in_str {
            // Escape sequences (ADR-0064): a backslash skips the next
            // character, so `\\"` stays inside the string.
            if c == b'\\' {
                i += 2;
            } else {
                if c == b'"' {
                    in_str = false;
                }
                i += 1;
            }
        } else if in_block {
            if c == b'*' && b.get(i + 1) == Some(&b'/') {
                in_block = false;
                i += 2;
            } else {
                i += 1;
            }
        } else if c == b'"' {
            in_str = true;
            i += 1;
        } else if c == b';' {
            if block_depth == 0 {
                push_piece(&mut pieces, text, start, i);
                start = i + 1;
            }
            i += 1;
        } else if c == b'=' {
            // `def name(...) = expr`, an expression body, no `end`.
            pending_def = false;
            i += 1;
        } else if c.is_ascii_alphabetic() || c == b'_' {
            // Scan a whole identifier so `do_it` and `endgame` are not
            // the words `do` and `end`.
            let word_start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            match &text[word_start..i] {
                "def" => pending_def = true,
                "do" if pending_def => {
                    block_depth += 1;
                    pending_def = false;
                }
                "end" if block_depth > 0 => block_depth -= 1,
                _ => {}
            }
        } else if c == b'/' && b.get(i + 1) == Some(&b'/') {
            // `//` comments to the end of the line.
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if c == b'#' {
            // `#` comments to the end of the line.
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            in_block = true;
            i += 2;
        } else {
            i += 1;
        }
    }
    push_piece(&mut pieces, text, start, text.len());
    pieces
}

fn push_piece<'a>(pieces: &mut Vec<&'a str>, text: &'a str, from: usize, to: usize) {
    let piece = text[from..to].trim();
    if !piece.is_empty() {
        pieces.push(piece);
    }
}

/// The number of statements [`split_statements`] sees in a script:
/// trimmed, non-empty pieces, split at `;` and newline outside strings
/// and block comments. A hosted facade bounds a note with this, so its
/// count is exactly what a run would execute (ADR-0100).
pub fn statement_count(text: &str) -> usize {
    split_statements(text).len()
}

/// Recognize a shell command in an input line. Anything else (including
/// `save` or `language` without an argument) is `None`: the caller
/// evaluates it, exactly as the CLI always has.
pub fn classify(line: &str) -> Option<Command> {
    let line = line.trim();
    // Order matters: "save script " must win over the shorter "save ".
    if let Some(name) = line.strip_prefix("save script ") {
        let name = name.trim();
        if !name.is_empty() {
            return Some(Command::SaveScript {
                name: name.to_string(),
            });
        }
        return None;
    }
    if let Some(name) = line.strip_prefix("save ") {
        let name = name.trim();
        if !name.is_empty() {
            return Some(Command::Save {
                name: name.to_string(),
            });
        }
        return None;
    }
    if let Some(code) = line.strip_prefix("language ") {
        let code = code.trim();
        if !code.is_empty() {
            return Some(Command::Language {
                code: code.to_string(),
            });
        }
        return None;
    }
    if let Some(name) = line.strip_prefix("theme ") {
        let name = name.trim();
        if !name.is_empty() {
            return Some(Command::Theme {
                name: name.to_string(),
            });
        }
        return None;
    }
    if let Some(source) = line.strip_prefix("table ") {
        let source = source.trim();
        if !source.is_empty() {
            return Some(Command::Table {
                source: source.to_string(),
            });
        }
        return None;
    }
    if line == "reset" {
        return Some(Command::Reset);
    }
    if line == "clear history" {
        return Some(Command::ClearHistory);
    }
    None
}

/// A `last_line` qualifies as a savable script only if it was a real
/// evaluation, not another shell command.
fn savable(source: &str) -> bool {
    !source.starts_with("save")
        && !source.starts_with("language")
        && !source.starts_with("table")
        && !source.starts_with("quit")
}

/// Resolve a command against the session: validation and source lookups.
/// `Err` carries the localized message to show the user.
pub fn prepare(
    cmd: &Command,
    session: &Session,
    localizer: &Localizer,
) -> Result<Prepared, String> {
    match cmd {
        Command::Save { name } => {
            // a function first, then a constant (ADR-0012)
            if let Some(source) = session.def_sources().get(name) {
                return Ok(Prepared::SaveFunction {
                    name: name.clone(),
                    source: source.clone(),
                });
            }
            match session.const_sources().get(name) {
                Some(source) => Ok(Prepared::SaveConstant {
                    name: name.clone(),
                    source: source.clone(),
                }),
                None => Err(localizer.lookup_args("no-definition", &[("name", name)])),
            }
        }
        Command::SaveScript { name } => match session.last_line() {
            Some(source) if savable(source) => Ok(Prepared::SaveScript {
                name: name.clone(),
                source: source.to_string(),
            }),
            _ => Err(localizer.lookup("nothing-to-save")),
        },
        Command::Language { code } => {
            if epher_i18n::SUPPORTED_LOCALES.contains(&code.as_str()) {
                Ok(Prepared::Language { code: code.clone() })
            } else {
                Err(localizer.lookup_args(
                    "unsupported-language",
                    &[
                        ("code", code),
                        ("supported", &epher_i18n::SUPPORTED_LOCALES.join(", ")),
                    ],
                ))
            }
        }
        Command::Theme { name } => {
            if matches!(name.as_str(), "light" | "dark" | "night") {
                Ok(Prepared::Theme { name: name.clone() })
            } else {
                Err(localizer
                    .lookup_args("unsupported-theme", &[("supported", "light, dark, night")]))
            }
        }
        Command::Table { source } => {
            let spec =
                epher_core::graph::parse_table_source(source).map_err(|e| format!("error: {e}"))?;
            let rows = match &spec.values {
                // The `values <list>` column mode (ADR-0054): rows at
                // the list's x values instead of an even grid.
                Some(vexpr) => {
                    let evaluated = epher_core::eval(vexpr, session.env())
                        .map_err(|e| format!("error: {e}"))?;
                    let epher_core::Value::List(items) = &evaluated else {
                        return Err(format!(
                            "error: {}",
                            epher_core::EpherError::Type(
                                KeyedMessage::new(
                                    "err-type-the-values-argument-must-be-a-list",
                                    "the values argument must be a list",
                                    vec![],
                                ))
                        ));
                    };
                    let mut xs = Vec::with_capacity(items.len());
                    for item in items {
                        match item {
                            epher_core::Value::Float(x) => xs.push(*x),
                            other => {
                                return Err(format!(
                                    "error: {}",
                                    epher_core::EpherError::Type(
                                        KeyedMessage::new(
                                            "err-type-the-values-list-holds-numbers-got",
                                            "the values list holds numbers, got {other}",
                                            vec![("other", format!("{:?}", other))],
                                        ))
                                ));
                            }
                        }
                    }
                    epher_core::graph::table_rows_at(
                        &spec.expr,
                        spec.derivative.as_ref(),
                        &xs,
                        session.env(),
                    )
                    .map_err(|e| format!("error: {e}"))?
                }
                None => epher_core::graph::table_rows(
                    &spec.expr,
                    spec.derivative.as_ref(),
                    spec.x_min,
                    spec.x_max,
                    spec.points,
                    session.env(),
                ),
            };
            // The `exact`/`approx` suffix overrides the session's
            // exact-fraction display for this one table (ADR-0054).
            let exact = spec.exact.unwrap_or(session.display().exact_fractions);
            Ok(Prepared::Table {
                text: format_table(&rows, exact),
            })
        }
        // `reset` never reaches prepare: run_command handles it before
        // the resolve/persist path, because it mutates the session (a
        // `&mut` prepare does not have). This arm only keeps the match
        // exhaustive.
        Command::Reset => Err(localizer.lookup("reset-ok")),
        // `clear history` never reaches prepare either: run_command
        // handles it before the resolve/persist path (ADR-0096).
        Command::ClearHistory => Err(localizer.lookup("history-cleared")),
    }
}

/// A trimmed, monospace-readable number for table columns (the same
/// graph-scale formatting the renderers use).
fn fmt(v: f64) -> String {
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

/// Render table rows as aligned monospace text; undefined y cells show an
/// em dash (TI-style blank rows). `exact` switches the cells to the
/// session's exact-fraction display (ADR-0044): a cell whose value
/// reconstructs as a small-denominator fraction shows `1/3` instead of
/// `0.333`.
fn format_table(rows: &[(f64, Option<f64>, Option<f64>)], exact: bool) -> String {
    const W: usize = 10;
    let has_derivative = rows.iter().any(|(_, _, d)| d.is_some());
    let mut out = if has_derivative {
        String::from(format!("{:>W$}  {:>W$}  {:>W$}\n", "x", "y", "y'"))
    } else {
        String::from(format!("{:>W$}  {:>W$}\n", "x", "y"))
    };
    let cell = |v: Option<f64>| -> String {
        match v {
            Some(v) => {
                if exact {
                    if let Some(r) = epher_core::reconstruct_fraction(v, 1000, 5e-13) {
                        // Same rule as the result line (ADR-0051): a
                        // terminating decimal stays a decimal.
                        if !epher_core::terminating_decimal(&r) {
                            return format!("{r}");
                        }
                    }
                }
                fmt(v)
            }
            None => "n/a".to_string(),
        }
    };
    for (x, y, d) in rows {
        if has_derivative {
            out.push_str(&format!(
                "{:>W$}  {:>W$}  {:>W$}\n",
                fmt(*x),
                cell(*y),
                cell(*d)
            ));
        } else {
            out.push_str(&format!("{:>W$}  {:>W$}\n", fmt(*x), cell(*y)));
        }
    }
    out.pop();
    out
}

/// The localized success message for a prepared command.
pub fn message(prepared: &Prepared, localizer: &Localizer) -> String {
    match prepared {
        Prepared::SaveFunction { name, .. } => localizer.lookup_args("saved", &[("name", name)]),
        Prepared::SaveConstant { name, .. } => localizer.lookup_args("saved", &[("name", name)]),
        Prepared::SaveScript { name, .. } => {
            localizer.lookup_args("saved-script", &[("name", name)])
        }
        Prepared::Language { code, .. } => localizer.lookup_args("language-set", &[("code", code)]),
        Prepared::Theme { name, .. } => {
            let label = match name.as_str() {
                "light" => localizer.lookup("theme-light"),
                "night" => localizer.lookup("theme-night"),
                _ => localizer.lookup("theme-dark"),
            };
            localizer.lookup_args("theme-set", &[("name", &label)])
        }
        Prepared::Table { text } => text.clone(),
    }
}

/// Strip the bidi isolating characters Fluent wraps around interpolated
/// values (U+2068/U+2069). Browsers want them (they keep RTL fragments
/// readable); terminals render them as invisible-but-annoying gaps, so the
/// CLI and TUI pass every message through here.
pub fn plain(message: String) -> String {
    message
        .chars()
        .filter(|c| *c != '\u{2068}' && *c != '\u{2069}')
        .collect()
}

/// The outcome of handling a command: the message to show, plus the new
/// language preference when it changed (shells re-resolve their Localizer).
/// `error` marks the message as a diagnostic: the CLI prints those to
/// stderr (ADR-0013), while successful messages stay on stdout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handled {
    pub message: String,
    pub error: bool,
    pub language: Option<String>,
    /// The new theme preference when a `theme` command changed it
    /// (frontends re-apply their palette).
    pub theme: Option<String>,
}

impl Handled {
    /// A successful answer: message to stdout, no language switch.
    fn ok(message: String) -> Self {
        Handled {
            message,
            error: false,
            language: None,
            theme: None,
        }
    }

    /// A rejected command: message to stderr, store untouched.
    fn err(message: String) -> Self {
        Handled {
            message,
            error: true,
            language: None,
            theme: None,
        }
    }
}

/// Handle a command for a native shell: prepare, persist, and answer with
/// the localized message (or the prepare error, without touching the store).
pub fn run_command<S: Storage>(
    cmd: &Command,
    session: &mut Session,
    store: &DocStore<S>,
    localizer: &Localizer,
) -> Handled {
    // `reset` is a session mutation, not a store write: handle it before
    // the prepare/persist path (ADR-0012 amendment).
    if matches!(cmd, Command::Reset) {
        session.reset();
        return Handled::ok(localizer.lookup("reset-ok"));
    }
    // `clear history` is the same kind of session mutation (ADR-0096):
    // empty the transcript here; the frontend's per-line save persists
    // it (the TUI and the web save explicitly after this call, the REPL
    // and CLI save at the end of every line).
    if matches!(cmd, Command::ClearHistory) {
        session.clear_history();
        return Handled::ok(localizer.lookup("history-cleared"));
    }
    let prepared = match prepare(cmd, session, localizer) {
        Ok(p) => p,
        Err(msg) => return Handled::err(msg),
    };
    let result = match &prepared {
        Prepared::SaveFunction { name, source } => persist::save_function(store, name, source),
        Prepared::SaveConstant { name, source } => persist::save_constant(store, name, source),
        Prepared::SaveScript { name, source } => persist::save_script(store, name, source),
        Prepared::Language { code } => persist::save_language(store, code),
        Prepared::Theme { name } => persist::save_theme(store, name),
        // A table is pure computation; nothing to persist.
        Prepared::Table { .. } => Ok(()),
    };
    match result {
        Ok(()) => {
            let language = if let Prepared::Language { code } = &prepared {
                Some(code.clone())
            } else {
                None
            };
            let theme = if let Prepared::Theme { name } = &prepared {
                Some(name.clone())
            } else {
                None
            };
            let mut handled = Handled::ok(message(&prepared, localizer));
            handled.language = language;
            handled.theme = theme;
            handled
        }
        Err(e) => Handled::err(e.to_string()),
    }
}

// ---------------------------------------------------------------------------
// Script runs (ADR-0069): the language server's run request drives the
// same statement loop the CLI's script-file run uses, and the run's
// plots render to in-memory SVG documents instead of files. One
// grammar, one evaluator, a second consumer of the loop.

/// One statement's result in a script run. `display` is the
/// calculator's own rendering (None: the statement produced no value,
/// like a `def`); `error` marks the failing statement, whose message
/// arrives without the CLI's `error: ` voice (the pane styles it).
/// `line` is the 0-based source line the statement starts on. `svgs`
/// is the plot state at the end of this statement, captured only for
/// graph statements (ADR-0100): a note can put each graph under the
/// statement that produced it. A line rebuilt from an analysis pass
/// (`epher_projection::analysis::reconstruct_run`) always carries an
/// empty list: reconstruction refuses a script with any dispatched
/// piece, and plots are dispatched, so it never rebuilds a graph
/// statement and never renders a plot.
pub struct ScriptLine {
    pub line: u32,
    pub source: String,
    pub display: Option<String>,
    pub error: bool,
    pub svgs: Vec<String>,
}

/// A finished script run (ADR-0069): the per-statement lines plus the
/// run's plots, rendered as in-memory SVG documents. The run is
/// hermetic: a fresh session evaluates the text, so machine state (the
/// saved store) never leaks into an editor's results.
pub struct ScriptRun {
    pub lines: Vec<ScriptLine>,
    pub svgs: Vec<String>,
}

/// What a plot statement's prefix asks the shell to draw, with the
/// text that follows the prefix. The bare `solar3d` carries `now()`,
/// the scene as of now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlotKind<'a> {
    Graph(&'a str),
    Surface(&'a str),
    Solar3d(&'a str),
}

/// The plot statement this piece asks for, or `None` when it is no
/// plot. One grammar for the run's dispatch ([`run_script`]) and for
/// the list the analysis masks ([`is_dispatched_piece`]), so a new
/// plot prefix cannot be dispatched by one and missed by the other.
pub fn plot_kind(piece: &str) -> Option<PlotKind<'_>> {
    let piece = piece.trim();
    if let Some(source) = piece.strip_prefix("graph ") {
        Some(PlotKind::Graph(source))
    } else if let Some(source) = piece.strip_prefix("graph3d ") {
        Some(PlotKind::Surface(source))
    } else if let Some(source) = piece.strip_prefix("solar3d ") {
        Some(PlotKind::Solar3d(source))
    } else if piece == "solar3d" {
        // Bare `solar3d` plots the solar system as of now: the hover
        // hint promises exactly that, and `now()` is the catalog's
        // current-Julian-Date builtin.
        Some(PlotKind::Solar3d("now()"))
    } else {
        None
    }
}

/// True when the shells dispatch this piece as a plot statement
/// (ADR-0014 command lines): `graph ` or `graph3d ` with a source, or
/// `solar3d` with or without one.
pub fn is_plot_piece(piece: &str) -> bool {
    plot_kind(piece).is_some()
}

/// True when the shells dispatch this statement piece themselves and
/// the evaluator never sees it: a plot piece ([`is_plot_piece`]) or a
/// store-backed command (`save`, `language`, `theme`, `table`, `reset`,
/// `clear history`), which a hermetic run skips rather than fakes.
pub fn is_dispatched_piece(piece: &str) -> bool {
    is_plot_piece(piece) || classify(piece.trim()).is_some()
}

/// Byte ranges of the pieces [`is_dispatched_piece`] accepts, in
/// document order. An analyzer masks these before parsing: the parser
/// has no statement for `graph3d sin(x)*cos(y)`, so without the mask
/// every plot line squiggles as "expected ';' or a newline" with the
/// span sitting on the parameters after the keyword - on lines the run
/// itself executes happily.
pub fn dispatched_piece_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    let base = text.as_ptr() as usize;
    split_statements(text)
        .into_iter()
        .filter(|piece| is_dispatched_piece(piece))
        .map(|piece| {
            let start = piece.as_ptr() as usize - base;
            start..start + piece.len()
        })
        .collect()
}

/// Run `text` as a script (ADR-0069): one live session across the
/// statements, a function defined early is available later,
/// `graph`/`graph3d`/`solar3d` lines plot into the run's plot state,
/// and errors do not stop the pass; the same loop
/// `epher file.es` uses, with the output captured instead of printed.
/// Store-backed shell commands (`save`, `language`, `theme`) are inert
/// here: the run is hermetic, so they are skipped rather than faked.
pub fn run_script(text: &str, localizer: &Localizer) -> ScriptRun {
    run_script_themed(text, localizer, epher_core::graph_svg::SvgPalette::Dark, false)
}

/// [`run_script`] whose plot documents wear `palette` and paint it as
/// their canvas (ADR-0102): the pane documents the language server
/// answers `epher/run` with carry their own background, so the picture
/// is legible in an editor pane, a tool window, or whatever viewer an
/// editor hands the file to. The plain [`run_script`] keeps the export
/// contract (ADR-0055): transparent documents, the default palette.
pub fn run_script_themed(
    text: &str,
    localizer: &Localizer,
    palette: epher_core::graph_svg::SvgPalette,
    paint_canvas: bool,
) -> ScriptRun {
    let mut session = Session::default();
    let mut plots = plots::Plots::new();
    let mut lines = Vec::new();
    let mut cursor = 0usize;
    let mut lines_seen = 0u32;
    for piece in split_statements(text) {
        let piece = piece.trim();
        if piece.is_empty() {
            continue;
        }
        // The 0-based line the statement starts on: statements come in
        // order, so the piece is found from the running cursor. The
        // newline count is carried forward incrementally: recounting
        // from the top of the text per statement made large scripts
        // quadratic (minutes of pure compute for megabytes of code).
        let offset = text[cursor..]
            .find(piece)
            .map(|at| cursor + at)
            .unwrap_or(cursor);
        lines_seen += text[cursor..offset].matches('\n').count() as u32;
        cursor = offset + piece.len();
        let line = lines_seen;

        // The plot grammar dispatches on the line prefix, exactly as
        // the CLI's entries do.
        let plot = match plot_kind(piece) {
            Some(PlotKind::Graph(source)) => {
                Some(plots.submit_graph(source, session.env(), localizer))
            }
            Some(PlotKind::Surface(source)) => {
                Some(plots.submit_surface(source, session.env(), localizer))
            }
            Some(PlotKind::Solar3d(source)) => {
                Some(plots.submit_solar3d(source, session.env(), localizer))
            }
            None => None,
        };
        if let Some(out) = plot {
            // The plot state as it stands after this statement, exactly
            // as the results pane would render it: cumulative by design,
            // so a second graph draws both curves.
            lines.push(ScriptLine {
                line,
                source: piece.to_string(),
                display: Some(out.message),
                error: out.error,
                svgs: plots.svg_documents(true, session.env(), localizer, palette, paint_canvas),
            });
            continue;
        }
        // Store-backed shell commands (`save`, `language`, `theme`) are
        // inert in a hermetic run. The table is pure computation: its
        // multi-line rendering is the result (ADR-0054), so it runs and
        // the pane shows it with its newlines preserved.
        if let Some(cmd) = classify(piece) {
            if matches!(cmd, Command::Table { .. }) {
                match prepare(&cmd, &session, localizer) {
                    Ok(prepared) => lines.push(ScriptLine {
                        line,
                        source: piece.to_string(),
                        display: Some(message(&prepared, localizer)),
                        error: false,
                        svgs: Vec::new(),
                    }),
                    Err(msg) => lines.push(ScriptLine {
                        line,
                        source: piece.to_string(),
                        display: Some(msg),
                        error: true,
                        svgs: Vec::new(),
                    }),
                }
            } else {
                lines.push(ScriptLine {
                    line,
                    source: piece.to_string(),
                    display: None,
                    error: false,
                    svgs: Vec::new(),
                });
            }
            continue;
        }
        let out = session.submit_all(piece);
        let error = out.starts_with("error: ");
        lines.push(ScriptLine {
            line,
            source: piece.to_string(),
            display: if out.is_empty() {
                None
            } else {
                Some(out.strip_prefix("error: ").unwrap_or(&out).to_string())
            },
            error,
            svgs: Vec::new(),
        });
    }
    ScriptRun {
        lines,
        svgs: plots.svg_documents(true, session.env(), localizer, palette, paint_canvas),
    }
}
