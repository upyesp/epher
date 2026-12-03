//! Theme tokens (ADR-0017 as amended, ADR-0100): light, dark, night and
//! System as one palette every frontend derives its colours from.

use epher_ui::{contrast_ratio, Rgb, SystemAppearance, Theme};

/// The hex literal a palette entry was lifted from. The model itself is
/// data plus contrast (ADR-0100); spelling a colour like CSS belongs to
/// the test that compares the palettes with the stylesheet's values.
fn hex(rgb: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b)
}

#[test]
fn the_four_themes_round_trip_through_their_names() {
    let names: Vec<&str> = Theme::ALL.iter().map(|t| t.as_str()).collect();
    assert_eq!(names, ["light", "dark", "night", "system"]);
    for theme in Theme::ALL {
        assert_eq!(Theme::from_str(theme.as_str()), Some(theme));
    }
    // The stored setting is a name; anything else is not a theme.
    assert_eq!(Theme::from_str("sepia"), None);
}

#[test]
fn system_resolves_through_the_os_appearance() {
    // System is the OS answer: Light on a light OS, Dark on a dark one.
    assert_eq!(
        Theme::System.resolved(SystemAppearance::Light),
        Theme::Light
    );
    assert_eq!(Theme::System.resolved(SystemAppearance::Dark), Theme::Dark);
    // The fixed themes ignore the OS.
    assert_eq!(Theme::Night.resolved(SystemAppearance::Light), Theme::Night);
    // Its token set is the resolved theme's, byte for byte.
    assert_eq!(
        Theme::System.palette(SystemAppearance::Dark),
        Theme::Dark.palette(SystemAppearance::Light)
    );
}

#[test]
fn the_palettes_are_the_values_the_web_stylesheet_carries() {
    // The three palettes were lifted from crates/web/index.html's CSS
    // custom properties (ADR-0017); these literals are the contract the
    // stylesheet is checked against.
    let dark = Theme::Dark.palette(SystemAppearance::Light);
    assert_eq!(hex(dark.bg), "#141416");
    assert_eq!(hex(dark.panel), "#1d1f22");
    assert_eq!(hex(dark.border), "#6a6b70");
    assert_eq!(hex(dark.text), "#f5f6f7");
    assert_eq!(hex(dark.muted), "#9a9ba2");
    assert_eq!(hex(dark.accent), "#2dd4bf");
    assert_eq!(hex(dark.danger), "#ff7b72");
    assert_eq!(hex(dark.on_accent), "#0b1512");
    assert_eq!(
        dark.curves.map(hex),
        ["#4da3ff".to_string(), "#ffb340".into(), "#c39dff".into()]
    );

    let light = Theme::Light.palette(SystemAppearance::Dark);
    assert_eq!(hex(light.bg), "#f7f8f8");
    assert_eq!(hex(light.panel), "#ffffff");
    assert_eq!(hex(light.border), "#80858a");
    assert_eq!(hex(light.text), "#1b1d1f");
    assert_eq!(hex(light.muted), "#565d63");
    assert_eq!(hex(light.accent), "#0e8074");
    assert_eq!(hex(light.danger), "#a3231a");
    assert_eq!(hex(light.on_accent), "#ffffff");

    let night = Theme::Night.palette(SystemAppearance::Light);
    assert_eq!(hex(night.bg), "#0d0000");
    assert_eq!(hex(night.panel), "#170404");
    assert_eq!(hex(night.border), "#aa4033");
    assert_eq!(hex(night.text), "#ffb3a8");
    assert_eq!(hex(night.muted), "#d98878");
    assert_eq!(hex(night.accent), "#ff6b5a");
    assert_eq!(hex(night.on_accent), "#1a0000");
    // Night stays warm: no blue channel above the red one in its curves.
    for curve in night.curves {
        assert!(curve.r >= curve.b, "{} leaks blue", hex(curve));
    }
}

#[test]
fn the_documented_contrast_ratios_hold_from_these_tokens() {
    // The table in docs/accessibility.md, computed from the tokens with
    // the WCAG formula. Every row is checked here, so the table cannot
    // go stale against a palette change.
    let ratio = |theme: Theme, a: fn(&epher_ui::ThemeColors) -> Rgb| {
        let colors = theme.palette(SystemAppearance::Dark);
        ((contrast_ratio(a(colors), colors.bg) * 10.0).round()) / 10.0
    };
    for (theme, text, text_panel, muted, accent, accent_panel, on_accent, danger) in [
        (Theme::Light, 15.9, 16.9, 6.3, 4.5, 4.8, 4.8, 7.0),
        (Theme::Dark, 17.0, 15.3, 6.6, 9.9, 8.9, 10.0, 7.3),
        (Theme::Night, 12.1, 11.6, 7.6, 7.4, 7.1, 7.2, 12.1),
    ] {
        let name = theme.as_str();
        assert_eq!(ratio(theme, |c| c.text), text, "{name} text on canvas");
        assert_eq!(
            ((contrast_ratio(
                theme.palette(SystemAppearance::Dark).text,
                theme.palette(SystemAppearance::Dark).panel,
            ) * 10.0)
                .round())
                / 10.0,
            text_panel,
            "{name} text on panel"
        );
        assert_eq!(ratio(theme, |c| c.muted), muted, "{name} muted");
        assert_eq!(ratio(theme, |c| c.accent), accent, "{name} accent");
        assert_eq!(
            ((contrast_ratio(
                theme.palette(SystemAppearance::Dark).accent,
                theme.palette(SystemAppearance::Dark).panel,
            ) * 10.0)
                .round())
                / 10.0,
            accent_panel,
            "{name} accent on panel"
        );
        assert_eq!(
            ((contrast_ratio(
                theme.palette(SystemAppearance::Dark).on_accent,
                theme.palette(SystemAppearance::Dark).accent,
            ) * 10.0)
                .round())
                / 10.0,
            on_accent,
            "{name} on-accent"
        );
        assert_eq!(ratio(theme, |c| c.danger), danger, "{name} danger");
        assert!(ratio(theme, |c| c.text) >= 4.5);
        assert!(ratio(theme, |c| c.accent) >= 4.5);
    }

    // The non-text floors: boundaries and curves clear 3:1. The exact
    // border and curve ratios are in the same table.
    let border_bg = [(Theme::Light, 3.5), (Theme::Dark, 3.5), (Theme::Night, 3.4)];
    let border_panel = [(Theme::Light, 3.7), (Theme::Dark, 3.1), (Theme::Night, 3.3)];
    for (theme, expected) in border_bg {
        assert_eq!(
            ratio(theme, |c| c.border),
            expected,
            "{} border",
            theme.as_str()
        );
    }
    for (theme, expected) in border_panel {
        let colors = theme.palette(SystemAppearance::Dark);
        let value = ((contrast_ratio(colors.border, colors.panel) * 10.0).round()) / 10.0;
        assert_eq!(value, expected, "{} border on panel", theme.as_str());
    }
    let curves = [
        (Theme::Light, [5.2, 5.1, 5.2]),
        (Theme::Dark, [7.0, 10.3, 8.4]),
        (Theme::Night, [11.6, 10.3, 5.1]),
    ];
    for (theme, expected) in curves {
        let colors = theme.palette(SystemAppearance::Dark);
        for (i, want) in expected.iter().enumerate() {
            let value = ((contrast_ratio(colors.curves[i], colors.bg) * 10.0).round()) / 10.0;
            assert_eq!(value, *want, "{} curve {}", theme.as_str(), i + 1);
            assert!(value >= 3.0);
        }
    }
}

#[test]
fn contrast_ratio_spans_the_wcag_range() {
    let black = Rgb::new(0, 0, 0);
    let white = Rgb::new(255, 255, 255);
    assert!((contrast_ratio(black, white) - 21.0).abs() < 0.01);
    assert_eq!(contrast_ratio(white, white), 1.0);
    assert_eq!(contrast_ratio(black, black), 1.0);
    // Order does not matter.
    assert!((contrast_ratio(white, black) - contrast_ratio(black, white)).abs() < 1e-12);
}
