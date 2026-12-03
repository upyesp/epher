//! The stylesheet's theme tokens are the UI model's tokens (ADR-0017,
//! ADR-0100). The CSS is still the web's paint source and is still written
//! by hand in `index.html`; until it is generated from `epher-ui`, this
//! test is the lock that keeps the two from drifting.

const CSS: &str = include_str!("../index.html");

/// The body of one CSS rule, from its selector's `{` to its `}`.
fn block(selector: &str) -> &'static str {
    let start = CSS
        .find(selector)
        .unwrap_or_else(|| panic!("the stylesheet has no rule for {selector}"));
    let rest = &CSS[start..];
    let open = rest.find('{').expect("rule opens");
    let close = rest.find('}').expect("rule closes");
    &rest[open + 1..close]
}

/// One custom property's value in a rule: the hex literal, lowercased.
fn token(rule: &str, name: &str) -> String {
    let needle = format!("{name}:");
    let at = rule
        .find(&needle)
        .unwrap_or_else(|| panic!("the rule has no {name}"));
    let rest = rule[at + needle.len()..].trim_start();
    let value = rest.split(';').next().expect("property ends").trim();
    value.to_lowercase()
}

#[test]
fn the_stylesheet_carries_the_models_palette() {
    for (selector, colors) in [
        (":root, :root[data-theme=\"dark\"]", &epher_ui::DARK),
        (":root[data-theme=\"light\"]", &epher_ui::LIGHT),
        (":root[data-theme=\"night\"]", &epher_ui::NIGHT),
    ] {
        let rule = block(selector);
        for (name, value) in [
            ("--bg", colors.bg),
            ("--panel", colors.panel),
            ("--border", colors.border),
            ("--text", colors.text),
            ("--muted", colors.muted),
            ("--accent", colors.accent),
            ("--danger", colors.danger),
            ("--on-accent", colors.on_accent),
        ] {
            assert_eq!(
                token(rule, name),
                value.hex(),
                "{selector} carries a stale {name}"
            );
        }
    }
}

#[test]
fn the_stylesheet_curve_palette_is_the_models() {
    for (prefix, colors) in [
        ("", &epher_ui::DARK),
        (":root[data-theme=\"light\"] ", &epher_ui::LIGHT),
        (":root[data-theme=\"night\"] ", &epher_ui::NIGHT),
    ] {
        for (i, curve) in colors.curves.iter().enumerate() {
            let selector = format!("{prefix}.curve-{}", i + 1);
            let rule = block(&format!("{selector} "));
            assert_eq!(
                token(rule, "--curve"),
                curve.hex(),
                "{selector} carries a stale curve colour"
            );
        }
    }
}
