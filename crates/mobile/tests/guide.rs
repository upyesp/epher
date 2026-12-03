//! The guide surface through the facade (ADR-0104): the chapter titles for
//! the table of contents and the block tree the native views render.

use epher_mobile::{guide_blocks, guide_chapters, GuideBlock};

fn spans_text(spans: &[epher_mobile::GuideSpan]) -> String {
    spans.iter().map(|span| span.text.as_str()).collect()
}

#[test]
fn chapters_come_from_the_guide_parser() {
    let markdown =
        "# epher guide\n\nIntro.\n\n## Arithmetic\n\nBody.\n\n## Units and **constants**\n\nMore.\n";
    assert_eq!(
        guide_chapters(markdown.to_string()),
        vec!["Arithmetic".to_string(), "Units and constants".to_string()]
    );
}

#[test]
fn the_block_tree_carries_text_marks_and_example_fences() {
    let markdown = "## Arithmetic\n\nA paragraph with **bold**, *italic* and `code`.\n\n- one\n- two\n\n```epher\n2 + 3 * 4\n```\n\n```text\n14\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |\n";
    let blocks = guide_blocks(markdown.to_string());
    assert_eq!(blocks.len(), 6);
    assert!(matches!(blocks[0], GuideBlock::Heading { level: 2, .. }));
    match &blocks[1] {
        GuideBlock::Paragraph { spans } => {
            assert_eq!(spans_text(spans), "A paragraph with bold, italic and code.");
            assert!(spans.iter().any(|span| span.strong && span.text == "bold"));
            assert!(spans.iter().any(|span| span.em && span.text == "italic"));
            assert!(spans.iter().any(|span| span.code && span.text == "code"));
        }
        other => panic!("expected a paragraph, got {other:?}"),
    }
    match &blocks[2] {
        GuideBlock::List { ordered, items } => {
            assert!(!ordered);
            assert_eq!(items.len(), 2);
            assert_eq!(spans_text(&items[1]), "two");
        }
        other => panic!("expected a list, got {other:?}"),
    }
    match &blocks[3] {
        GuideBlock::Code {
            language,
            source,
            example,
        } => {
            assert_eq!(language, "epher");
            assert_eq!(source, "2 + 3 * 4");
            assert!(example, "an epher fence stages an example");
        }
        other => panic!("expected a code block, got {other:?}"),
    }
    match &blocks[4] {
        GuideBlock::Code {
            language, example, ..
        } => {
            assert_eq!(language, "text");
            assert!(!example, "a transcript is not a tappable example");
        }
        other => panic!("expected a code block, got {other:?}"),
    }
    match &blocks[5] {
        GuideBlock::Table { header, rows } => {
            assert_eq!(spans_text(&header[0]), "a");
            assert_eq!(rows.len(), 1);
            assert_eq!(spans_text(&rows[0][1]), "2");
        }
        other => panic!("expected a table, got {other:?}"),
    }
}

#[test]
fn the_shipped_guide_parses_into_blocks_in_every_locale() {
    let guide = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/guide");
    for locale in ["ar", "de", "en", "es", "fr", "hi", "pt", "zh-CN"] {
        let path = guide.join(format!("{locale}.md"));
        let markdown = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("guide {}: {error}", path.display()));
        let blocks = guide_blocks(markdown);
        assert!(!blocks.is_empty(), "guide {locale} has no blocks");
        assert!(
            blocks
                .iter()
                .any(|block| matches!(block, GuideBlock::Heading { level: 1, .. })),
            "guide {locale} has no title"
        );
    }
}
