//! The SVG export's palette and the web stylesheet's colours are one
//! copy (issue #325): core owns the data the export draws, and this
//! file parses the stylesheet's custom properties and fails when the
//! stylesheet changes without the palette following, or the other way
//! round. The live pane wears the stylesheet; the export wears core's
//! palette; this check is the promise that both wear the same colours.

use epher_core::graph_svg::{SvgColors, SvgPalette};

/// The stylesheet, `crates/web/index.html`, as one string.
fn stylesheet() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/index.html"))
        .expect("crates/web/index.html exists")
}

/// The body of the first `{ ... }` block that follows `open_pattern`.
/// The theme token blocks are the first occurrences of their selectors;
/// the curve override rules reuse the light and night selectors further
/// down, so rule matching below goes line by line instead.
fn token_block(css: &str, open_pattern: &str) -> String {
    let at = css
        .find(open_pattern)
        .unwrap_or_else(|| panic!("stylesheet has no {open_pattern}"));
    let open = at
        + open_pattern.len()
        + css[at + open_pattern.len()..]
            .find('{')
            .unwrap_or_else(|| panic!("{open_pattern} never opens a block"));
    let close = open
        + css[open..]
            .find('}')
            .unwrap_or_else(|| panic!("{open_pattern} never closes its block"));
    css[open + 1..close].to_string()
}

/// A custom property's value inside a token block, comments stripped.
fn property(block: &str, name: &str) -> String {
    let marker = format!("{name}:");
    let at = block
        .find(&marker)
        .unwrap_or_else(|| panic!("token block has no {name}"));
    let rest = &block[at + marker.len()..];
    let end = rest.find(';').unwrap_or(rest.len());
    let value = rest[..end]
        .split("/*")
        .next()
        .unwrap_or_default()
        .trim()
        .to_string();
    assert!(
        value.starts_with('#'),
        "{name} must stay a hex literal for this check, got: {value}"
    );
    value
}

/// The colour a rule line assigns, matched by the full selector
/// prefix. Line-wise matching keeps the bare `.curve-N` rules from
/// swallowing the theme-scoped ones, whose selectors contain them.
fn rule_value(css: &str, selector_prefix: &str) -> String {
    for line in css.lines() {
        let line = line.trim_start();
        if let Some(rest) = line.strip_prefix(selector_prefix) {
            let rest = rest.trim_start();
            let end = rest
                .find(';')
                .unwrap_or_else(|| panic!("rule {selector_prefix} has no terminator"));
            return rest[..end].trim().to_string();
        }
    }
    panic!("stylesheet has no rule {selector_prefix}");
}

fn curve_rule(theme: &str, n: usize) -> String {
    if theme == "dark" {
        format!(".curve-{n} {{ --curve: ")
    } else {
        format!(":root[data-theme=\"{theme}\"] .curve-{n} {{ --curve: ")
    }
}

#[test]
fn the_export_palette_matches_the_stylesheet() {
    let css = stylesheet();
    for (palette, theme, selector) in [
        (
            SvgPalette::Dark,
            "dark",
            ":root, :root[data-theme=\"dark\"]",
        ),
        (SvgPalette::Light, "light", ":root[data-theme=\"light\"]"),
        (SvgPalette::Night, "night", ":root[data-theme=\"night\"]"),
    ] {
        let block = token_block(&css, selector);
        let c: SvgColors = palette.colors();
        assert_eq!(c.text, property(&block, "--text"), "{theme}: --text");
        assert_eq!(c.muted, property(&block, "--muted"), "{theme}: --muted");
        assert_eq!(c.background, property(&block, "--bg"), "{theme}: --bg");
        assert_eq!(c.accent, property(&block, "--accent"), "{theme}: --accent");

        // Curve 0 tracks the accent in both copies: the stylesheet says
        // so with var(--accent), the palette by using the same value.
        assert_eq!(
            rule_value(&css, ".curve-0 { --curve: "),
            "var(--accent)",
            "{theme}: curve-0 keeps tracking --accent"
        );
        assert_eq!(c.curves[0], c.accent, "{theme}: curve-0 is the accent");
        for (n, curve) in c.curves.iter().enumerate().skip(1) {
            assert_eq!(
                *curve,
                rule_value(&css, &curve_rule(theme, n)),
                "{theme}: curve-{n}"
            );
        }
    }
}
