//! The guide's core data over the FFI (ADR-0053, ADR-0104).
//!
//! On this base `epher_guide` renders the markdown two ways (HTML for the
//! web and the website, plain text for the TUI) and exposes the chapter
//! titles. The apps bundle the same `site/guide/*.md` files and draw them
//! natively, so the titles are the one piece of parsed guide data core
//! already offers. The structured block tree is #309's work; when it lands
//! in `epher_guide`, the block calls join this module and the guide tab
//! renders from them instead of from the markdown.

/// The top-level chapter titles (`## ` headings) of a guide document, in
/// order, with inline marks stripped. The in-app table of contents is
/// built from this list, so it localises with the guide.
#[uniffi::export]
pub fn guide_chapters(markdown: String) -> Vec<String> {
    epher_guide::chapters(&markdown)
}
