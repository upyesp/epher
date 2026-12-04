//! The System theme choice (issue #317, ADR-0017 amendment): the
//! resolution from a stored choice plus the media query answer down to
//! the stylesheet token set that renders. Pure logic, pinned here so
//! the browser wiring around it stays thin.

use epher_web::{effective_theme, is_theme_choice};

#[test]
fn system_follows_the_media_query() {
    assert_eq!(effective_theme("system", true), "light");
    assert_eq!(effective_theme("system", false), "dark");
}

#[test]
fn explicit_choices_ignore_the_media_query() {
    assert_eq!(effective_theme("light", true), "light");
    assert_eq!(effective_theme("light", false), "light");
    assert_eq!(effective_theme("dark", true), "dark");
    assert_eq!(effective_theme("night", false), "night");
}

#[test]
fn an_unknown_choice_falls_back_to_dark_the_app_default() {
    assert_eq!(effective_theme("nonsense", true), "dark");
    assert_eq!(effective_theme("", false), "dark");
}

#[test]
fn the_choice_validator_accepts_exactly_the_four_menu_entries() {
    for name in ["system", "light", "dark", "night"] {
        assert!(is_theme_choice(name), "{name} is a choice");
    }
    for name in ["", "auto", "SYSTEM", "Light", "solarized"] {
        assert!(!is_theme_choice(name), "{name} is not a choice");
    }
}
