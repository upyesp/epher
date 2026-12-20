//! The document model: what one open file looks like to the analysis,
//! and the pass that keeps it current (ADR-0066, ADR-0100).
//!
//! Every change re-runs the whole file on a fresh [`Session`] through
//! [`evaluation_trace`]: evaluation is deterministic and step-bounded,
//! so the simplest correct pass is also the fast one. The pass yields
//! everything the editor features need at once: ranged diagnostics,
//! inline-result hints, classified tokens for coloring and hover, and
//! the session state for completion.

use std::collections::HashMap;

use crate::markdown::{offset_at, position_at, utf16_len, Projection};
use epher_core::{
    catalog, evaluation_trace, format_value, supplementary_catalog, token_classes, CatalogKind,
    DisplayPrefs, Session, Span, SpannedToken, StatementOutcome, TokenClass, Value,
};
use epher_shell::ScriptLine;

/// One open document, current as of `version`.
pub struct Document {
    /// The text exactly as the client sent it: the wire truth every
    /// position and range answers in (ADR-0088).
    pub text: String,
    pub version: i32,
    /// The epher text the analysis runs on: `text` itself, or the
    /// markdown fences' content concatenated (ADR-0088).
    script: String,
    /// The markdown projection, present only for markdown documents.
    projection: Option<Projection>,
    /// Byte offset where each script line starts (line 0 starts at 0).
    line_starts: Vec<usize>,
    /// The latest analysis pass. A parse failure is its first error
    /// outcome, spanning the offending token.
    pub outcomes: Vec<StatementOutcome>,
    pub tokens: Vec<SpannedToken>,
    pub session: Session,
}

impl Document {
    /// Analyze `text` afresh: a fresh Session runs the whole file, and
    /// the outcomes, tokens, and session state are cached for the
    /// editor's requests until the next change.
    pub fn new(text: String, version: i32) -> Self {
        Self::open(text, version, false)
    }

    /// Open with markdown-ness decided by the caller: the didOpen
    /// language id, or the URI suffix when the client sends none
    /// (ADR-0088). A markdown document analyzes its fences' content
    /// as one virtual script; every position the wire sees travels
    /// through the projection, in and out.
    pub fn open(text: String, version: i32, markdown: bool) -> Self {
        let projection = if markdown {
            Some(Projection::extract(&text))
        } else {
            None
        };
        let script = projection
            .as_ref()
            .map_or_else(|| text.clone(), |p| p.script().to_string());
        let line_starts = line_starts(&script);
        let mut session = Session::default();
        // The shells dispatch the plot prefixes and the store commands
        // before the evaluator ever sees them - the parser has no
        // statement for `graph3d sin(x)*cos(y)`, so analyzing the raw
        // script squiggled every plot line with "expected ';' or a
        // newline" on the parameters after the keyword. Mask the
        // dispatched pieces out (equal length, so every span stays
        // aligned) and analyze the rest; epher_shell owns the list.
        let mut masked = script.clone();
        for range in epher_shell::dispatched_piece_ranges(&script) {
            let blank = " ".repeat(range.len());
            masked.replace_range(range, &blank);
        }
        let outcomes = evaluation_trace(&mut session, &masked);
        let tokens = token_classes(&script).unwrap_or_default();
        Document {
            text,
            version,
            script,
            projection,
            line_starts,
            outcomes,
            tokens,
            session,
        }
    }

    /// Whether this document is a markdown projection (ADR-0088).
    pub fn is_markdown(&self) -> bool {
        self.projection.is_some()
    }

    /// The virtual script the analysis runs on: `text` itself for a
    /// plain document, the fences' content for markdown.
    pub fn script(&self) -> &str {
        &self.script
    }

    /// The markdown projection, when this document is markdown.
    pub fn projection(&self) -> Option<&Projection> {
        self.projection.as_ref()
    }

    /// Byte offset <- LSP position (0-based line, UTF-16 column).
    /// Markdown positions map into the fences; a position outside
    /// them maps to nothing (ADR-0088).
    pub fn offset_of(&self, position: lsp_types::Position) -> Option<usize> {
        if let Some(projection) = &self.projection {
            return projection.offset_in(position);
        }
        offset_at(&self.text, &self.line_starts, position)
    }

    /// LSP position <- byte offset, in the wire text's coordinates:
    /// script offsets map out through the markdown projection when
    /// there is one (ADR-0088).
    pub fn position_of(&self, offset: usize) -> lsp_types::Position {
        if let Some(projection) = &self.projection {
            return projection.position_out(offset);
        }
        position_at(&self.text, &self.line_starts, offset)
    }

    /// The span as an LSP range.
    pub fn range_of(&self, span: Span) -> lsp_types::Range {
        lsp_types::Range {
            start: self.position_of(span.start),
            end: self.position_of(span.end),
        }
    }

    /// Diagnostics for the current pass: every statement that evaluated
    /// to an error, as one squiggle on that statement.
    pub fn diagnostics(&self) -> Vec<lsp_types::Diagnostic> {
        let mut out = Vec::new();
        for outcome in &self.outcomes {
            if let Some(error) = &outcome.error {
                out.push(diagnostic(self.range_of(outcome.span), &error.to_string()));
            }
        }
        out
    }

    /// Inline results (ADR-0066): one hint per value-producing
    /// statement, at the statement's end, labeled with the
    /// calculator's own rendering. Hints whose statements land in
    /// `range` only; a markdown range covers the fences it touches
    /// (ADR-0088).
    pub fn inlay_hints(&self, range: lsp_types::Range) -> Vec<lsp_types::InlayHint> {
        let (lo, hi) = self.script_span(range);
        let mut hints = Vec::new();
        for outcome in &self.outcomes {
            let Some(display) = &outcome.display else {
                continue;
            };
            if outcome.span.end < lo || outcome.span.end > hi {
                continue;
            }
            hints.push(lsp_types::InlayHint {
                position: self.position_of(outcome.span.end),
                label: lsp_types::InlayHintLabel::String(format!("= {display}")),
                kind: None,
                text_edits: None,
                tooltip: None,
                padding_left: Some(true),
                padding_right: None,
                data: None,
            });
        }
        hints
    }

    /// A wire range in script coordinates: identity over a plain
    /// document, the union of the fences a range touches over
    /// markdown (ADR-0088).
    fn script_span(&self, range: lsp_types::Range) -> (usize, usize) {
        match &self.projection {
            Some(projection) => projection.span_in(range),
            None => (
                offset_at(&self.text, &self.line_starts, range.start).unwrap_or(0),
                offset_at(&self.text, &self.line_starts, range.end).unwrap_or(self.text.len()),
            ),
        }
    }

    /// Hover: what the name under the cursor means. Keywords and
    /// statement-command words answer first, then user-defined names,
    /// then the builtin catalogs — every reserved spelling gets an
    /// answer, so hover is consistent across the editors (ADR-0069).
    pub fn hover(&self, position: lsp_types::Position) -> Option<String> {
        let offset = self.offset_of(position)?;
        let token = self
            .tokens
            .iter()
            .find(|t| t.span.start <= offset && offset <= t.span.end)?;
        if token.class == TokenClass::Keyword {
            return keyword_hover(&token.text);
        }
        if token.class != TokenClass::Name {
            return None;
        }
        let name = &token.text;

        if let Some(sig) = self.session.env().function_signature(name) {
            let source = self
                .session
                .def_sources()
                .get(name)
                .map(|s| format!("\n```epher\n{s}\n```"))
                .unwrap_or_default();
            return Some(format!("**{sig}**: user-defined function{source}"));
        }
        if let Some(value) = self.session.env().get(name) {
            return Some(format!(
                "**{name}**: a variable in this document\n\n= {}",
                format_value(value, &DisplayPrefs::default())
            ));
        }
        if let Some(value) = self.session.env().constant(name) {
            return Some(format!(
                "**{name}**: a `const` in this document\n\n= {}",
                format_value(value, &DisplayPrefs::default())
            ));
        }
        for entry in catalog().iter().chain(supplementary_catalog()) {
            if entry.name != name {
                continue;
            }
            let kind_word = if entry.is_constant() {
                "constant"
            } else {
                "function"
            };
            let value_line = match builtin_value(entry.name, entry.kind) {
                Some(v) => format!("\n\n= {}", format_value(&v, &DisplayPrefs::default())),
                None => String::new(),
            };
            return Some(format!(
                "**{}** ({}): {}{value_line}",
                entry.signature, kind_word, entry.description
            ));
        }
        None
    }

    /// Where the name under the cursor is defined in this document, as
    /// a wire range: the name token at its `def` or `const` line, or
    /// at the assignment that bound it. Only the document's own names
    /// answer (the session env is the record of that, hover's order);
    /// builtins and unknowns have no source location, so they answer
    /// null and never an error. eglot turns the range into an xref, so
    /// `M-.` jumps just like hover answers what the name means.
    pub fn definition(&self, position: lsp_types::Position) -> Option<lsp_types::Range> {
        let offset = self.offset_of(position)?;
        let token = self
            .tokens
            .iter()
            .find(|t| t.span.start <= offset && offset <= t.span.end)?;
        if token.class != TokenClass::Name {
            return None;
        }
        let name = &token.text;
        let ours = self.session.env().function_signature(name).is_some()
            || self.session.env().constant(name).is_some()
            || self.session.env().get(name).is_some();
        if !ours {
            return None;
        }
        self.def_site(name).map(|span| self.range_of(span))
    }

    /// The first token site that binds `name`: the name after a `def`
    /// or `const` keyword, or the name of the first `name = ...`
    /// assignment. Operator tokens carry no text of their own (they
    /// classify by shape), so a candidate's operator is read back out
    /// of the script by its span; `==` is a different spelling and
    /// never matches.
    fn def_site(&self, name: &str) -> Option<Span> {
        for (i, token) in self.tokens.iter().enumerate() {
            if token.class == TokenClass::Keyword && (token.text == "def" || token.text == "const")
            {
                if let Some(next) = self.tokens.get(i + 1) {
                    if next.class == TokenClass::Name && next.text == name {
                        return Some(next.span);
                    }
                }
            }
            if token.class == TokenClass::Name && token.text == name {
                if let Some(next) = self.tokens.get(i + 1) {
                    let operator = &self.script[next.span.start..next.span.end];
                    if next.class == TokenClass::Operator && operator == "=" {
                        return Some(token.span);
                    }
                }
            }
        }
        None
    }

    /// Completion: builtins (curated + supplementary), keywords, and
    /// the document's own names. The client filters by prefix; the
    /// server sends everything it knows, sorted by label.
    pub fn completions(&self) -> Vec<lsp_types::CompletionItem> {
        use lsp_types::CompletionItemKind as K;
        let mut items = Vec::new();
        for entry in catalog().iter().chain(supplementary_catalog()) {
            items.push(lsp_types::CompletionItem {
                label: entry.name.to_string(),
                kind: Some(if entry.is_constant() {
                    K::CONSTANT
                } else {
                    K::FUNCTION
                }),
                detail: Some(format!("{}: {}", entry.signature, entry.description)),
                ..Default::default()
            });
        }
        items.extend(snippet_items());
        for name in self.session.env().binding_names() {
            let detail = self
                .session
                .env()
                .get(&name)
                .map(|v| format!("= {}", format_value(v, &DisplayPrefs::default())));
            items.push(lsp_types::CompletionItem {
                label: name,
                kind: Some(K::VARIABLE),
                detail,
                ..Default::default()
            });
        }
        for name in self.session.env().constant_names() {
            items.push(lsp_types::CompletionItem {
                label: name,
                kind: Some(K::CONSTANT),
                ..Default::default()
            });
        }
        for name in self.session.env().function_names() {
            let detail = self.session.env().function_signature(&name);
            items.push(lsp_types::CompletionItem {
                label: name,
                kind: Some(K::FUNCTION),
                detail,
                ..Default::default()
            });
        }
        for kw in epher_core::KEYWORDS {
            items.push(lsp_types::CompletionItem {
                label: (*kw).to_string(),
                kind: Some(K::KEYWORD),
                ..Default::default()
            });
        }
        // The statement-command words complete too, with the same
        // one-line hint hover gives (ADR-0069: every editor answers
        // with the same words).
        for (word, hint) in [
            ("graph", "plot a curve: graph <expression> from a to b"),
            ("graph3d", "plot a surface: graph3d <expression>"),
            ("solar3d", "plot the solar system state"),
            ("save", "store a definition for later sessions: save name"),
            ("table", "print values: table <expression> from a to b"),
        ] {
            items.push(lsp_types::CompletionItem {
                label: word.to_string(),
                kind: Some(K::KEYWORD),
                detail: Some(hint.to_string()),
                ..Default::default()
            });
        }
        items.sort_by(|a, b| a.label.cmp(&b.label));
        items.dedup_by(|a, b| a.label == b.label);
        items
    }

    /// Semantic tokens: the classified token stream, delta-encoded.
    pub fn semantic_tokens(&self) -> lsp_types::SemanticTokens {
        let mut data = Vec::new();
        let mut last_line = 0u32;
        let mut last_start = 0u32;
        for token in &self.tokens {
            let kind = match token.class {
                TokenClass::Number => TOKEN_NUMBER,
                TokenClass::Keyword => TOKEN_KEYWORD,
                TokenClass::Operator => TOKEN_OPERATOR,
                TokenClass::String => TOKEN_STRING,
                TokenClass::Unit => TOKEN_UNIT,
                TokenClass::Name => {
                    // a name directly followed by `(` is a call
                    if self.script[token.span.end..].starts_with('(') {
                        TOKEN_FUNCTION
                    } else {
                        TOKEN_VARIABLE
                    }
                }
            };
            let position = self.position_of(token.span.start);
            let delta_line = position.line - last_line;
            let delta_start = if delta_line == 0 {
                position.character - last_start
            } else {
                position.character
            };
            last_line = position.line;
            last_start = position.character;
            data.push(lsp_types::SemanticToken {
                delta_line,
                delta_start,
                // Token lengths are UTF-16 code units, the unit the
                // LSP wire counts (ADR-0088; the byte count this
                // replaces mis-sized every token with non-ASCII
                // text).
                length: utf16_len(&self.script[token.span.start..token.span.end]),
                token_type: kind,
                token_modifiers_bitset: 0,
            });
        }
        lsp_types::SemanticTokens {
            result_id: None,
            data,
        }
    }
}

pub const TOKEN_NUMBER: u32 = 0;
pub const TOKEN_VARIABLE: u32 = 1;
pub const TOKEN_FUNCTION: u32 = 2;
pub const TOKEN_KEYWORD: u32 = 3;
pub const TOKEN_OPERATOR: u32 = 4;
pub const TOKEN_STRING: u32 = 5;
pub const TOKEN_UNIT: u32 = 6;

pub fn semantic_token_types() -> Vec<lsp_types::SemanticTokenType> {
    vec![
        lsp_types::SemanticTokenType::NUMBER,
        lsp_types::SemanticTokenType::VARIABLE,
        lsp_types::SemanticTokenType::FUNCTION,
        lsp_types::SemanticTokenType::KEYWORD,
        lsp_types::SemanticTokenType::OPERATOR,
        lsp_types::SemanticTokenType::STRING,
        lsp_types::SemanticTokenType::new("unit"),
    ]
}

/// The shared snippet assets, as completion items. One JSON file in the
/// repository is the source every client reads, shipped inside the
/// server so editors without a snippet engine of their own get them
/// too (ADR-0066).
fn snippet_items() -> Vec<lsp_types::CompletionItem> {
    const SNIPPETS: &str = include_str!("../../../clients/shared/epher-snippets.json");
    let Ok(raw) = serde_json::from_str::<serde_json::Value>(SNIPPETS) else {
        return Vec::new();
    };
    let Some(entries) = raw.as_object() else {
        return Vec::new();
    };
    entries
        .values()
        .filter_map(|snippet| {
            let prefix = snippet.get("prefix")?.as_str()?.to_string();
            let body = snippet.get("body")?.as_array()?;
            let text = body
                .iter()
                .filter_map(|line| line.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            let description = snippet
                .get("description")
                .and_then(|d| d.as_str())
                .map(str::to_string);
            Some(lsp_types::CompletionItem {
                label: prefix,
                kind: None,
                detail: description,
                insert_text: Some(text),
                insert_text_format: Some(lsp_types::InsertTextFormat::SNIPPET),
                ..Default::default()
            })
        })
        .collect()
}

fn diagnostic(range: lsp_types::Range, message: &str) -> lsp_types::Diagnostic {
    lsp_types::Diagnostic {
        range,
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        code: None,
        code_description: None,
        source: Some("epher".to_string()),
        message: message.to_string(),
        related_information: None,
        tags: None,
        data: None,
    }
}

/// The run payload rebuilt from a finished analysis pass, without
/// evaluating again (ADR-0069). A document's first open analyzes the
/// whole file; the editor's Run command then asks for the same text's
/// per-statement report, and re-evaluating meant paying the same
/// computation twice, which on the long astronomy scripts is the
/// better part of a minute.
///
/// The reconstruction is exact only when the analysis pass saw the
/// whole run's work: no dispatched pieces (`graph`/`graph3d`/`solar3d`
/// lines, shell commands like `table` - the analysis masks those out,
/// and the run renders plots and multi-line tables the trace never
/// sees), and no evaluation error (the trace is fail-fast, so outcomes
/// after the first error do not exist, while the run carries on). When
/// either fails, or the piece walk does not line up with the trace,
/// this returns `None` and the caller runs the script the direct way.
/// The line shape matches `epher_shell::run_script` field for field:
/// same line numbers (each statement's starting line), same source
/// text, same `= value` displays, same error messages.
pub fn reconstruct_run(text: &str, outcomes: &[StatementOutcome]) -> Option<Vec<ScriptLine>> {
    // A failed pass is fail-fast: it saw only a prefix of the
    // statements, while the run carries on past errors.
    if outcomes.iter().any(|o| o.error.is_some()) {
        return None;
    }
    if !epher_shell::dispatched_piece_ranges(text).is_empty() {
        return None;
    }
    let mut lines = Vec::new();
    let mut used = 0usize; // outcomes consumed so far
                           // Line numbering mirrors `run_script` exactly: newlines count only
                           // in the gaps between pieces, so a multiline `def` block reports
                           // its first line and the next piece continues one line down.
    let mut cursor = 0usize;
    let mut lines_seen = 0u32;
    for piece in epher_shell::split_statements(text) {
        let trimmed = piece.trim();
        if trimmed.is_empty() {
            continue;
        }
        let offset = text[cursor..]
            .find(trimmed)
            .map(|at| cursor + at)
            .unwrap_or(cursor);
        lines_seen += text[cursor..offset].matches('\n').count() as u32;
        cursor = offset + trimmed.len();
        let line_no = lines_seen;
        let start = offset;
        let end = offset + trimmed.len();
        // The statements this piece spans; a comment or blank piece
        // spans none, and `run_script` still lists it with no value.
        let first = used;
        while used < outcomes.len()
            && outcomes[used].span.start >= start
            && outcomes[used].span.start < end
        {
            used += 1;
        }
        let spanned = &outcomes[first..used];
        if spanned.is_empty() {
            lines.push(ScriptLine {
                line: line_no,
                source: trimmed.to_string(),
                display: None,
                error: false,
                svgs: Vec::new(),
            });
            continue;
        }
        // The run joins a piece's values as the calculator prints
        // them (`= 3\n= 4`); the trace stores the same rendering
        // without the `= ` prefix.
        let mut parts: Vec<String> = Vec::with_capacity(spanned.len());
        let mut errored = false;
        for outcome in spanned {
            if let Some(error) = &outcome.error {
                errored = true;
                parts.push(error.to_string());
            } else if let Some(display) = &outcome.display {
                parts.push(format!("= {display}"));
            }
        }
        lines.push(ScriptLine {
            line: line_no,
            source: trimmed.to_string(),
            display: if parts.is_empty() {
                None
            } else {
                Some(parts.join("\n"))
            },
            error: errored,
            svgs: Vec::new(),
        });
    }
    // Every outcome must have landed in some piece; anything else
    // means the walk misunderstood the document, so refuse.
    if used != outcomes.len() {
        return None;
    }
    Some(lines)
}

/// The run's statements as wire data (ADR-0069 amendment): the
/// verbatim fields every editor reads today, plus the result pane's
/// presentation shaped by the core pane contract (ADR-0078) - each
/// display line's tier, verdict, unit, grid, and folded list, and
/// which statement carries the run's answer (the pane's
/// last-line-is-the-answer rule). Returns the statement array and
/// the source line number that carries the answer, for renderers
/// that scroll to it. Text-first renderers ignore the presentation
/// and print `display` verbatim; graphical ones (the VS Code
/// webview, the JetBrains browser panel) draw it.
pub fn statements_json(lines: &[ScriptLine]) -> (Vec<serde_json::Value>, Option<u32>) {
    // The transcript as the panes see it: one display line per
    // statement output line (`= 3\n= 4` joins a piece's values).
    let transcript: Vec<String> = lines
        .iter()
        .filter_map(|line| line.display.as_ref())
        .flat_map(|display| display.lines().map(str::to_string))
        .collect();
    // The answer rules judge only content lines, and a failure is
    // never the answer (ADR-0079). The pane contract detects
    // failures by their `error: ` text, which the run's display does
    // not carry (the shells add the prefix when they print), so the
    // error statements' lines stay out of the judgment here, and
    // their tiers are forced below.
    let mut judged: Vec<String> = Vec::new();
    let mut judged_index: Vec<usize> = Vec::new();
    let mut cursor = 0usize;
    for line in lines {
        if let Some(display) = &line.display {
            for l in display.lines() {
                if !line.error {
                    judged.push(l.to_string());
                    judged_index.push(cursor);
                }
                cursor += 1;
            }
        }
    }
    let present = epher_core::pane::present_transcript(&transcript);
    let answer = epher_core::pane::answer_index(&judged).map(|local| judged_index[local]);
    let mut out = Vec::with_capacity(lines.len());
    let mut cursor = 0usize;
    let mut answer_line = None;
    for line in lines {
        let mut entry = serde_json::json!({
            "line": line.line,
            "source": line.source,
            "display": line.display,
            "error": line.error,
        });
        if let Some(display) = &line.display {
            let count = display.lines().count();
            let slice = &present[cursor..cursor + count];
            let carries = answer.is_some_and(|a| a >= cursor && a < cursor + count);
            if carries {
                answer_line = Some(line.line);
            }
            // A failed statement is its own tier (ADR-0079) even if
            // its text ever failed to say "error: ".
            let pane_lines: Vec<serde_json::Value> = slice
                .iter()
                .map(|pane| {
                    let mut value = serde_json::to_value(pane).expect("presentation serializes");
                    if line.error {
                        value["kind"] = serde_json::json!("error");
                    }
                    value
                })
                .collect();
            entry["presentation"] = serde_json::json!({
                "lines": pane_lines,
                "answer": carries,
            });
            cursor += count;
        }
        out.push(entry);
    }
    (out, answer_line)
}

/// Translate the run payload's script line anchors into the
/// document's markdown lines (ADR-0088). Plain documents have no
/// projection and pass through untouched.
pub fn map_run_lines(
    statements: &mut [serde_json::Value],
    answer_line: &mut Option<u32>,
    projection: &Projection,
) {
    for statement in statements {
        if let Some(line) = statement.get("line").and_then(|v| v.as_u64()) {
            statement["line"] = serde_json::json!(projection.line_out(line as u32));
        }
    }
    if let Some(line) = answer_line {
        *line = projection.line_out(*line);
    }
}

/// The live value of a builtin constant, for hover (functions are not
/// values).
fn builtin_value(name: &str, kind: CatalogKind) -> Option<Value> {
    if kind == CatalogKind::Constant {
        return epher_core::evaluate(name).ok();
    }
    None
}

/// Byte offset where each line starts, line 0 at offset 0. Shared
/// with the markdown projection (ADR-0088).
pub(crate) fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0usize];
    for (i, c) in text.char_indices() {
        if c == '\n' {
            starts.push(i + 1);
        }
    }
    starts
}

/// The server's advertised capabilities, exactly what it answers.
pub fn server_capabilities() -> lsp_types::ServerCapabilities {
    use lsp_types::{
        CompletionOptions, HoverProviderCapability, OneOf, SemanticTokensFullOptions,
        SemanticTokensLegend, SemanticTokensOptions, ServerCapabilities,
        TextDocumentSyncCapability, TextDocumentSyncKind,
    };
    ServerCapabilities {
        text_document_sync: Some(TextDocumentSyncCapability::Kind(TextDocumentSyncKind::FULL)),
        hover_provider: Some(HoverProviderCapability::Simple(true)),
        definition_provider: Some(OneOf::Left(true)),
        completion_provider: Some(CompletionOptions::default()),
        semantic_tokens_provider: Some(
            lsp_types::SemanticTokensServerCapabilities::SemanticTokensOptions(
                SemanticTokensOptions {
                    work_done_progress_options: Default::default(),
                    legend: SemanticTokensLegend {
                        token_types: semantic_token_types(),
                        token_modifiers: vec![],
                    },
                    full: Some(SemanticTokensFullOptions::Bool(true)),
                    range: None,
                },
            ),
        ),
        inlay_hint_provider: Some(OneOf::Left(true)),
        ..Default::default()
    }
}

/// One-line hover per keyword and statement-command word: what the
/// construct does, in the calculator's own terms. The same word gets
/// the same answer in every editor (ADR-0069), and a spelling that is
/// not reserved falls through (a name's hover still wins downstream).
fn keyword_hover(word: &str) -> Option<String> {
    let text = match word {
        "and" => "joins two conditions: both must hold",
        "or" => "joins two conditions: either may hold",
        "xor" => "joins two conditions: exactly one may hold",
        "not" => "negates a condition",
        "break" => "leaves the enclosing `for` or `while` loop now",
        "continue" => "skips ahead to the next pass of the enclosing loop",
        "return" => "ends the function body now, yielding its answer",
        "const" => "`const name = value` fixes a named value for this document",
        "def" => "`def name(args) do ... end` (or `def name(args) = expression`) defines a reusable function",
        "share" => "`share name, name` promotes the script's definitions into the session",
        "do" => "opens a body: a function's, or a `for`/`while`/`if`",
        "end" => "closes the body opened by `do`",
        "else" => "the other branch of `if condition then ...`",
        "for" => "`for i in a to b do ... end` runs the body once per value of `i`",
        "if" => "`if condition then ... else ...` picks a branch",
        "in" => "binds the loop variable in `for i in a to b`",
        "step" => "sets the stride of a written range (`a to b step s`)",
        "solve" => "`solve equation for x` finds the values that satisfy an equation",
        "then" => "separates an `if` condition from its branch",
        "to" => "ends a written range (`from a to b`, `for i in a to b`)",
        "while" => "`while condition do ... end` repeats while the condition holds",
        "graph" => "`graph <expression> from a to b` plots a curve; the results pane renders it",
        "graph3d" => "`graph3d <expression>` plots a surface (or `param`-prefixed space curve); the results pane renders it",
        "solar3d" => "`solar3d` plots the solar system state; the results pane renders it",
        "save" => "`save name` (or `save script name`) stores a definition for later sessions",
        "table" => "`table <expression> from a to b [points n]` prints a table of values",
        _ => return None,
    };
    Some(format!("**{word}** {text}"))
}

/// The document store, keyed by URI text.
pub type Documents = HashMap<String, Document>;
