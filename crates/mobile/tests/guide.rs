//! The guide surface through the facade. The block tree (#309) is not in
//! `epher_guide` on this base, so the chapter titles are what crosses.

use epher_mobile::guide_chapters;

#[test]
fn chapters_come_from_the_guide_parser() {
    let markdown = "# epher guide\n\nIntro.\n\n## Arithmetic\n\nBody.\n\n## Units and **constants**\n\nMore.\n";
    assert_eq!(
        guide_chapters(markdown.to_string()),
        vec!["Arithmetic".to_string(), "Units and constants".to_string()]
    );
}

#[test]
fn a_document_without_chapters_has_an_empty_list() {
    assert!(guide_chapters("# Title\n\nOnly body text.\n".to_string()).is_empty());
}
