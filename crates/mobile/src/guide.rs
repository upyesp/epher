//! The guide's parsed data over the FFI (ADR-0053, ADR-0104).
//!
//! The apps bundle the same `site/guide/*.md` files the web and the TUI
//! read and draw them with native views. `epher_guide` owns both readers:
//! the chapter titles for the table of contents, and the structured block
//! tree the apps render. Nothing is re-parsed here; the records below are
//! the block tree flattened into UniFFI's vocabulary, one block in source
//! order, with the fence's source text carried so a tap can stage the
//! example.

use epher_guide::{blocks, Block, Span};

/// One run of guide text with the inline marks the source applies.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct GuideSpan {
    pub text: String,
    pub strong: bool,
    pub em: bool,
    pub code: bool,
}

/// One block of the guide, in source order.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum GuideBlock {
    /// An ATX heading, `level` 1 to 4.
    Heading { level: u8, spans: Vec<GuideSpan> },
    /// A paragraph: its source lines joined with a space.
    Paragraph { spans: Vec<GuideSpan> },
    /// A flat list; `ordered` is true for a numbered run.
    List {
        ordered: bool,
        items: Vec<Vec<GuideSpan>>,
    },
    /// A pipe table.
    Table {
        header: Vec<Vec<GuideSpan>>,
        rows: Vec<Vec<Vec<GuideSpan>>>,
    },
    /// A blockquote, its lines joined with a space.
    Quote { spans: Vec<GuideSpan> },
    /// A fenced code block. `example` is true for the `epher` and `sh`
    /// fences the guide stages as tappable examples (the convention
    /// `render_html` uses), and `source` is the exact text to insert.
    Code {
        language: String,
        source: String,
        example: bool,
    },
}

/// The top-level chapter titles (`## ` headings) of a guide document, in
/// order, with inline marks stripped. The in-app table of contents is
/// built from this list, so it localises with the guide.
#[uniffi::export]
pub fn guide_chapters(markdown: String) -> Vec<String> {
    epher_guide::chapters(&markdown)
}

/// Parse a guide document into its block tree.
#[uniffi::export]
pub fn guide_blocks(markdown: String) -> Vec<GuideBlock> {
    blocks(&markdown)
        .into_iter()
        .map(GuideBlock::from)
        .collect()
}

impl From<Span> for GuideSpan {
    fn from(span: Span) -> Self {
        Self {
            text: span.text,
            strong: span.strong,
            em: span.em,
            code: span.code,
        }
    }
}

fn spans(source: Vec<Span>) -> Vec<GuideSpan> {
    source.into_iter().map(GuideSpan::from).collect()
}

impl From<Block> for GuideBlock {
    fn from(block: Block) -> Self {
        match block {
            Block::Heading {
                level,
                spans: source,
            } => Self::Heading {
                level,
                spans: spans(source),
            },
            Block::Paragraph(source) => Self::Paragraph {
                spans: spans(source),
            },
            Block::List(list) => Self::List {
                ordered: list.ordered,
                items: list.items.into_iter().map(spans).collect(),
            },
            Block::Table(table) => Self::Table {
                header: table.header.into_iter().map(spans).collect(),
                rows: table
                    .rows
                    .into_iter()
                    .map(|row| row.into_iter().map(spans).collect())
                    .collect(),
            },
            Block::Quote(source) => Self::Quote {
                spans: spans(source),
            },
            Block::Code(code) => Self::Code {
                language: code.lang,
                source: code.source,
                example: code.example,
            },
        }
    }
}
