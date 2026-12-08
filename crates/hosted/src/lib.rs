//! The hosted facade (ADR-0100): an Extension that cannot spawn a
//! language server links the analysis instead. One call takes a note's
//! markdown and returns one JSON payload; every coordinate in it is
//! relative to the fence it came from, so the caller never needs the
//! document text or section information.
//!
//! # The payload
//!
//! ```json
//! {"fences":[
//!   {"content":"x = 6 * 7",
//!    "values":[{"line":0,"character":9,"label":"= 42"}],
//!    "diagnostics":[],"graphs":[]}
//! ]}
//! ```
//!
//! - `fences` lists the projected fences in document order, each with
//!   its verbatim `content`. An empty fence contributes nothing to the
//!   script, so it is not listed; a note without epher fences answers
//!   with an empty list.
//! - `values` are the strings the editors' inline results show
//!   (`= 42`), unfiltered and unformatted, anchored where the
//!   statement's evaluation ends: its last line for a multi-line
//!   statement.
//! - `diagnostics` are the server's own squiggles: a fence-relative
//!   range, the protocol severity number (1 error, 2 warning,
//!   3 information, 4 hint) and the message. A diagnostic outside
//!   every fence has no fence to belong to and is dropped.
//! - `graphs` holds one entry per successful `graph`, `graph3d` or
//!   `solar3d` statement: the plot state as it stands after that
//!   statement, rendered exactly as the results pane renders it. Two
//!   graph statements give two snapshots, the second holding both
//!   curves. A failed statement is left out even though its snapshot
//!   still holds the earlier curves, and a note that plots nothing
//!   never runs the shell.
//!
//! The payload carries no engine version: the plugin records the pinned
//! engine build when it vendors the wasm, and [`engine_version`] answers
//! the compiler's own version for a smoke test.
//!
//! Every line and character is 0-based, counted in UTF-16 code units as
//! the protocol counts them, and relative to the fence's first content
//! line. No absolute document position appears anywhere in the payload.
//!
//! # Semantics
//!
//! Every fence in a note concatenates into one script with one Session
//! (ADR-0088), so a definition in one fence serves every later fence,
//! and the shell-dispatched statements (`graph`, `graph3d`, `solar3d`
//! and the inert store commands) are masked from the analysis exactly
//! as the server masks them. The analysis reuses the server's document
//! model, so the values, the diagnostics and the fence grammar cannot
//! drift from the editors'.
//!
//! The output is deterministic, so the plugin can hash it: the same
//! markdown produces the same string, except for a `solar3d` scene,
//! which is drawn as of now.

use epher_projection::analysis::Document;
use epher_projection::lsp_types::{InlayHintLabel, Position, Range};
use epher_projection::markdown::Fence;
use serde::Serialize;
use wasm_bindgen::prelude::*;

/// The range every document-wide query covers. A markdown projection
/// turns it into the whole script.
const WHOLE_DOCUMENT: Range = Range {
    start: Position {
        line: 0,
        character: 0,
    },
    end: Position {
        line: u32::MAX,
        character: 0,
    },
};

/// The engine version: the crate's own version, which the train keeps
/// equal to `VERSION`. The payload does not carry it; the plugin pins
/// the engine build when it vendors the wasm, and this answers a smoke
/// test's "is the loaded build the pinned one?".
#[wasm_bindgen]
pub fn engine_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// The JSON contract's top level.
#[derive(Serialize)]
struct Payload {
    fences: Vec<FencePayload>,
}

/// Analyze one note's markdown into the payload a hosted Extension
/// renders: the fences in document order, each with its values,
/// diagnostics and graphs (ADR-0100).
#[wasm_bindgen]
pub fn analyze(markdown: &str) -> String {
    serde_json::to_string(&payload(markdown)).expect("the payload serializes")
}

/// Build the payload behind [`analyze`].
fn payload(markdown: &str) -> Payload {
    // The same `Document` the language server analyzes, over the same
    // markdown projection (ADR-0088), so the fence grammar and the
    // values cannot drift from the editors'.
    let document = Document::open(markdown.to_string(), 0, true);
    let projection = document.projection().expect("markdown always projects");
    let fences = projection.fences();
    let mut out: Vec<FencePayload> = fences
        .iter()
        .map(|fence| FencePayload {
            content: fence.content().to_string(),
            values: Vec::new(),
            diagnostics: Vec::new(),
            graphs: Vec::new(),
        })
        .collect();

    // Values: the editors' own inline results, anchored where the
    // statement's evaluation ends.
    for hint in document.inlay_hints(WHOLE_DOCUMENT) {
        let Some(index) = fence_at(&fences, hint.position.line) else {
            continue;
        };
        let InlayHintLabel::String(label) = hint.label else {
            continue;
        };
        out[index].values.push(ValuePayload {
            line: hint.position.line - fences[index].lines().start,
            character: hint.position.character,
            label,
        });
    }

    // Diagnostics: the server's own squiggles, as fence-relative
    // ranges. A range that starts outside every fence has no fence to
    // belong to, so it is dropped.
    for diagnostic in document.diagnostics() {
        let Some(index) = fence_at(&fences, diagnostic.range.start.line) else {
            continue;
        };
        let first = fences[index].lines().start;
        // A statement can straddle two fences (the projection joins
        // them with one newline), so the end is clipped to the fence
        // the range starts in.
        let last = fences[index].lines().end - 1;
        out[index].diagnostics.push(DiagnosticPayload {
            line: diagnostic.range.start.line - first,
            character: diagnostic.range.start.character,
            end_line: diagnostic.range.end.line.clamp(first, last) - first,
            end_character: diagnostic.range.end.character,
            severity: severity_number(diagnostic.severity),
            message: diagnostic.message,
        });
    }

    // Graphs: one shell run of the projected script, only when the
    // script plots something. Each graph statement carries the plot
    // state as it stands at that point (ADR-0100), exactly as the
    // results pane renders it; a statement that failed is left out
    // even though its snapshot still holds the earlier curves.
    let script = projection.script();
    if plots_something(script) {
        let localizer = epher_i18n::Localizer::resolve(None, &[]);
        let run = epher_shell::run_script(script, &localizer);
        for line in run.lines.iter().filter(|line| !line.error) {
            if line.svgs.is_empty() {
                continue;
            }
            let markdown_line = projection.line_out(line.line);
            let Some(index) = fence_at(&fences, markdown_line) else {
                continue;
            };
            out[index].graphs.push(GraphPayload {
                line: markdown_line - fences[index].lines().start,
                svgs: line.svgs.clone(),
            });
        }
    }

    Payload { fences: out }
}

/// Whether the script has a statement the shells dispatch as a plot:
/// `graph <source>`, `graph3d <source>`, or `solar3d` with or without
/// one. The prefixes match `epher_shell::run_script`'s dispatch.
fn plots_something(script: &str) -> bool {
    epher_shell::split_statements(script)
        .into_iter()
        .any(|piece| {
            let piece = piece.trim();
            piece.starts_with("graph ")
                || piece.starts_with("graph3d ")
                || piece == "solar3d"
                || piece.starts_with("solar3d ")
        })
}

/// The protocol number for a diagnostic severity: 1 error, 2 warning,
/// 3 information, 4 hint. `DiagnosticSeverity` is a transparent
/// newtype with no accessor, so its serialized form is the number; a
/// diagnostic without one counts as an error, like the server's.
fn severity_number(severity: Option<epher_projection::lsp_types::DiagnosticSeverity>) -> u8 {
    severity
        .and_then(|severity| serde_json::to_value(severity).ok())
        .and_then(|value| value.as_u64())
        .unwrap_or(1) as u8
}

/// The fence a markdown line belongs to, if any: an empty fence never
/// projects, so a line outside every listed fence has no owner.
fn fence_at(fences: &[Fence], line: u32) -> Option<usize> {
    fences
        .iter()
        .position(|fence| fence.lines().contains(&line))
}

/// One fence's entry in the payload.
#[derive(Serialize)]
struct FencePayload {
    content: String,
    values: Vec<ValuePayload>,
    diagnostics: Vec<DiagnosticPayload>,
    graphs: Vec<GraphPayload>,
}

/// One inline value, anchored at the statement's end.
#[derive(Serialize)]
struct ValuePayload {
    line: u32,
    character: u32,
    label: String,
}

/// One diagnostic, as a fence-relative range.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DiagnosticPayload {
    line: u32,
    character: u32,
    end_line: u32,
    end_character: u32,
    severity: u8,
    message: String,
}

/// The plot state after one graph statement.
#[derive(Serialize)]
struct GraphPayload {
    line: u32,
    svgs: Vec<String>,
}
