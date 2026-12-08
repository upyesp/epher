//! Write each fixture note's analysis payload beside it
//! (`fixtures/<name>.json`), so the plugin tests can consume the
//! committed files without Rust (ADR-0100, ticket #357).
//!
//! Run with:
//!
//! ```text
//! cargo run -p epher-hosted --example write_fixtures
//! ```
//!
//! The output is deterministic: the notes are visited in name order and
//! the payload has a fixed shape, so a plugin can hash the files.

use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    for note in notes(&root) {
        let markdown = fs::read_to_string(&note).expect("the fixture note reads");
        let payload = epher_hosted::analyze(&markdown);
        let json = note.with_extension("json");
        fs::write(&json, format!("{payload}\n")).expect("the fixture payload writes");
        println!("wrote {}", json.display());
    }
}

/// The fixture notes, in name order, so the writer's output order never
/// depends on the filesystem's.
fn notes(root: &Path) -> Vec<PathBuf> {
    let mut notes: Vec<PathBuf> = fs::read_dir(root)
        .expect("the fixtures directory reads")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "md"))
        .collect();
    notes.sort();
    notes
}
