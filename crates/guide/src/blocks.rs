//! The guide's structured block tree (ADR-0104).
//!
//! The iOS and Android apps (ADR-0098) have no WebView, so they cannot
//! show what [`render_html`](crate::render_html) generates; they render
//! native views from this tree instead. It is a second reader of the
//! same source, independent of the two existing renderers: ADR-0104
//! keeps `render_html` and `render_text` as they are, so this parser
//! mirrors their rules rather than sharing their code. Where the two
//! must agree, the tests in `lib.rs` hold them to it, the fence
//! convention in particular.

use crate::{heading, is_example_fence, is_ol_line, is_table_separator, strip_links, table_cells};

/// One run of guide text with the inline marks the source applies to
/// it. `strong`, `em` and `code` mirror the three inline constructs
/// `render_html` understands; a code run never carries `strong` or
/// `em`, because a code span's contents are literal text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Span {
    /// The run's text, with link syntax degraded to its label
    /// (ADR-0018: the in-app renderers display no links).
    pub text: String,
    /// `**bold**`
    pub strong: bool,
    /// `*italic*`
    pub em: bool,
    /// `` `code` ``
    pub code: bool,
}

/// One block of the guide, in source order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// An ATX heading; `level` is 1 to 4.
    Heading {
        /// The heading level, 1 for `# ` through 4 for `#### `.
        level: u8,
        /// The heading's text.
        spans: Vec<Span>,
    },
    /// A paragraph: its source lines joined with a space, the same
    /// text `render_html` puts in one `<p>`.
    Paragraph(Vec<Span>),
    /// A flat list.
    List(List),
    /// A pipe table.
    Table(Table),
    /// A blockquote: its source lines joined with a space.
    Quote(Vec<Span>),
    /// A fenced code block.
    Code(CodeBlock),
}

/// A flat list. The guide has no nested lists (ADR-0018 audited the
/// feature set), so a list is one run of items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct List {
    /// True for a numbered run (`1. `, `2. `), false for bullets
    /// (`- ` or `* `).
    pub ordered: bool,
    /// One entry per item, in source order.
    pub items: Vec<Vec<Span>>,
}

/// A pipe table. Alignment markers in the separator row are dropped,
/// and every body row is padded to the header's width with empty
/// cells, exactly as `render_html` does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    /// The header row's cells.
    pub header: Vec<Vec<Span>>,
    /// The body rows, each one cell per header column.
    pub rows: Vec<Vec<Vec<Span>>>,
}

/// A fenced code block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeBlock {
    /// The fence's info string (`epher`, `sh`, `text`, or empty for a
    /// bare fence).
    pub lang: String,
    /// The fence's exact text: its lines joined with `\n` and no
    /// trailing newline, the same bytes `render_html` puts in
    /// `data-code`.
    pub source: String,
    /// True when the fence is a tappable example on the web: the
    /// `epher` and `sh` fences (ADR-0018). False for transcripts and
    /// any other fence.
    pub example: bool,
}

/// Parse the guide markdown into its blocks, in source order.
///
/// The block boundaries follow [`render_html`](crate::render_html) line
/// for line, so a native renderer shows what the web overlay shows.
/// Headings and paragraphs keep their inline marks as [`Span`]s, which
/// is the one thing the text renderer's [`TLine`](crate::TLine) drops.
pub fn blocks(md: &str) -> Vec<Block> {
    let lines: Vec<&str> = md.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() {
            i += 1;
            continue;
        }
        if let Some(lang) = line.strip_prefix("```") {
            let lang = lang.trim();
            i += 1;
            let mut source = String::new();
            while i < lines.len() && !lines[i].starts_with("```") {
                if !source.is_empty() {
                    source.push('\n');
                }
                source.push_str(lines[i]);
                i += 1;
            }
            i += 1; // closing fence
            out.push(Block::Code(CodeBlock {
                lang: lang.to_string(),
                source,
                example: is_example_fence(lang),
            }));
            continue;
        }
        if let Some((level, rest)) = heading(line) {
            out.push(Block::Heading {
                level,
                spans: spans(rest),
            });
            i += 1;
            continue;
        }
        if line.starts_with('|') && i + 1 < lines.len() && is_table_separator(lines[i + 1]) {
            let header: Vec<Vec<Span>> = table_cells(line).into_iter().map(spans).collect();
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() && lines[i].starts_with('|') {
                let cells = table_cells(lines[i]);
                // Pad short rows and drop extra cells, so every row has
                // one entry per column like the HTML table's `<td>`s.
                rows.push(
                    (0..header.len())
                        .map(|n| spans(cells.get(n).copied().unwrap_or("")))
                        .collect(),
                );
                i += 1;
            }
            out.push(Block::Table(Table { header, rows }));
            continue;
        }
        if line == ">" || line.starts_with("> ") {
            let mut parts = Vec::new();
            while i < lines.len() && (lines[i] == ">" || lines[i].starts_with("> ")) {
                let rest = lines[i].strip_prefix("> ").unwrap_or("");
                if !rest.is_empty() {
                    parts.push(rest);
                }
                i += 1;
            }
            out.push(Block::Quote(spans(&parts.join(" "))));
            continue;
        }
        if line.starts_with("- ") || line.starts_with("* ") {
            let mut items = Vec::new();
            while i < lines.len() {
                match lines[i]
                    .strip_prefix("- ")
                    .or_else(|| lines[i].strip_prefix("* "))
                {
                    Some(item) => {
                        items.push(spans(item));
                        i += 1;
                    }
                    None => break,
                }
            }
            out.push(Block::List(List {
                ordered: false,
                items,
            }));
            continue;
        }
        if is_ol_line(line) {
            let mut items = Vec::new();
            while i < lines.len() && is_ol_line(lines[i]) {
                let dot = lines[i].find('.').unwrap();
                items.push(spans(&lines[i][dot + 2..]));
                i += 1;
            }
            out.push(Block::List(List {
                ordered: true,
                items,
            }));
            continue;
        }
        let mut parts = vec![line];
        i += 1;
        while i < lines.len() && paragraph_continues(lines[i]) {
            parts.push(lines[i]);
            i += 1;
        }
        out.push(Block::Paragraph(spans(&parts.join(" "))));
    }
    out
}

/// Whether a line inside a paragraph run is ordinary text. The same set
/// of openers [`render_html`](crate::render_html) checks, so a run ends
/// where the HTML puts a new element.
fn paragraph_continues(line: &str) -> bool {
    !line.trim().is_empty()
        && !line.starts_with("```")
        && heading(line).is_none()
        && !line.starts_with('|')
        && line != ">"
        && !line.starts_with("> ")
        && !line.starts_with("- ")
        && !line.starts_with("* ")
        && !is_ol_line(line)
}

/// Inline markdown to spans, mirroring the segmentation of
/// [`render_html`](crate::render_html)'s inline renderer: code spans win,
/// `**bold**` splits before `*italic*`, and links degrade to their
/// label. Empty runs are dropped because a renderer would show nothing
/// for them.
fn spans(s: &str) -> Vec<Span> {
    let mut out = Vec::new();
    for (i, seg) in s.split('`').enumerate() {
        if i % 2 == 1 {
            push(&mut out, seg, false, false, true);
            continue;
        }
        let linked = strip_links(seg);
        for (j, part) in linked.split("**").enumerate() {
            let strong = j % 2 == 1;
            for (k, sub) in part.split('*').enumerate() {
                push(&mut out, sub, strong, k % 2 == 1, false);
            }
        }
    }
    out
}

fn push(out: &mut Vec<Span>, text: &str, strong: bool, em: bool, code: bool) {
    if text.is_empty() {
        return;
    }
    out.push(Span {
        text: text.to_string(),
        strong,
        em,
        code,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(text: &str) -> Span {
        Span {
            text: text.to_string(),
            ..Span::default()
        }
    }

    fn marked(text: &str, strong: bool, em: bool) -> Span {
        Span {
            text: text.to_string(),
            strong,
            em,
            code: false,
        }
    }

    fn code(text: &str) -> Span {
        Span {
            text: text.to_string(),
            code: true,
            ..Span::default()
        }
    }

    #[test]
    fn headings_and_paragraphs_carry_their_inline_marks() {
        let md = "# Title\n\nA line with **bold**, *italic*, `code`, and a\nwrapped line.\n";
        let b = blocks(md);
        assert_eq!(b.len(), 2, "{b:?}");
        assert_eq!(
            b[0],
            Block::Heading {
                level: 1,
                spans: vec![plain("Title")]
            }
        );
        assert_eq!(
            b[1],
            Block::Paragraph(vec![
                plain("A line with "),
                marked("bold", true, false),
                plain(", "),
                marked("italic", false, true),
                plain(", "),
                code("code"),
                plain(", and a wrapped line."),
            ])
        );
    }

    #[test]
    fn lists_tables_and_quotes_keep_their_shape() {
        let md = "- one\n- two **bold**\n\n1. first\n2. second\n\n\
                  | a | b |\n|---|---|\n| 1 | 2 |\n| 3 |\n| 4 | 5 | 6 |\n\n> note\n> wrapped.\n";
        let b = blocks(md);
        assert_eq!(
            b,
            vec![
                Block::List(List {
                    ordered: false,
                    items: vec![
                        vec![plain("one")],
                        vec![plain("two "), marked("bold", true, false)],
                    ],
                }),
                Block::List(List {
                    ordered: true,
                    items: vec![vec![plain("first")], vec![plain("second")]],
                }),
                Block::Table(Table {
                    header: vec![vec![plain("a")], vec![plain("b")]],
                    // The short row is padded, the long one truncated to
                    // the header's width, as `render_html` does.
                    rows: vec![
                        vec![vec![plain("1")], vec![plain("2")]],
                        vec![vec![plain("3")], Vec::new()],
                        vec![vec![plain("4")], vec![plain("5")]],
                    ],
                }),
                Block::Quote(vec![plain("note wrapped.")]),
            ],
            "{b:?}"
        );
    }

    #[test]
    fn a_fence_is_a_block_with_its_language_and_exact_source() {
        let md = "Type this:\n\n```epher\n2 + 3 * 4\n```\n\n```sh\nepher graph save p.svg\n```\n\n\
                  ```text\n14\n```\n\n```\nbare\n```\n";
        let b = blocks(md);
        assert_eq!(
            b,
            vec![
                Block::Paragraph(vec![plain("Type this:")]),
                Block::Code(CodeBlock {
                    lang: "epher".to_string(),
                    source: "2 + 3 * 4".to_string(),
                    example: true,
                }),
                Block::Code(CodeBlock {
                    lang: "sh".to_string(),
                    source: "epher graph save p.svg".to_string(),
                    example: true,
                }),
                Block::Code(CodeBlock {
                    lang: "text".to_string(),
                    source: "14".to_string(),
                    example: false,
                }),
                Block::Code(CodeBlock {
                    lang: String::new(),
                    source: "bare".to_string(),
                    example: false,
                }),
            ],
            "{b:?}"
        );
    }
}
