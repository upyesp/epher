use epher_i18n::Localizer;

#[test]
fn lookup_uses_localized_catalog() {
    let l = Localizer::resolve(Some("fr"), &[]);
    assert_eq!(l.locale(), "fr");
    assert_eq!(l.lookup("app-name"), "epher");
}

#[test]
fn missing_key_falls_back_to_english_then_to_key() {
    let l = Localizer::resolve(Some("fr"), &[]);
    // "prompt" exists only in the English catalog → fallback
    assert_eq!(l.lookup("prompt"), "epher>");
    // unknown key → the key itself
    assert_eq!(l.lookup("no-such-key"), "no-such-key");
}

/// Fluent wraps interpolated values in bidi isolating characters (U+2068/69)
/// to prevent RTL text injection; a feature we keep. Strip them to assert on
/// the visible text.
fn strip_isolates(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '\u{2068}' && *c != '\u{2069}')
        .collect()
}

/// Every `err-*` message the English catalog defines must exist in every
/// locale (ADR-0098): a localised error is the point of the mechanism, so
/// a missing translation must fail a test, not fall back silently.
#[test]
fn error_keys_exist_in_every_locale() {
    let en = include_str!("../locales/en.ftl");
    let keys: Vec<&str> = en
        .lines()
        .filter_map(|l| l.split(' ').next())
        .filter(|k| k.starts_with("err-"))
        .collect();
    assert!(
        keys.contains(&"err-unknown-name"),
        "the error catalog went missing"
    );
    for locale in epher_i18n::SUPPORTED_LOCALES {
        let l = Localizer::resolve(Some(locale), &[]);
        for key in &keys {
            assert_ne!(l.lookup(key), *key, "{locale} is missing the error {key}");
        }
    }
}

#[test]
fn error_placeholders_are_filled() {
    let en = Localizer::resolve(Some("en"), &[]);
    assert_eq!(
        strip_isolates(&en.lookup_args("err-unknown-name", &[("name", "tax")])),
        "unknown name: tax"
    );
    // the acceptance case: a German TUI names the identifier
    let de = Localizer::resolve(Some("de"), &[]);
    assert_eq!(
        strip_isolates(&de.lookup_args("err-unknown-name", &[("name", "tax")])),
        "unbekannter Name: tax"
    );
    // ticket #331: the numeric Type cluster fills its typed argument
    assert_eq!(
        strip_isolates(&en.lookup_args("err-type-cannot-promote-decimal", &[("value", "inf")])),
        "cannot promote inf to a decimal"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args("err-type-cannot-promote-decimal", &[("value", "inf")])),
        "kann inf nicht zu einer Dezimalzahl befördern"
    );
    // ticket #333: the Parse cluster fills its typed arguments; the
    // literal-brace construct renders a real brace
    assert_eq!(
        strip_isolates(&en.lookup_args("err-parse-unexpected-character", &[("other", "'$'")])),
        "unexpected character: '$'"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args("err-parse-unexpected-character", &[("other", "'$'")])),
        "Unerwartetes Zeichen: '$'"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-parse-invalid-digit-after-prefix",
            &[("ch", "8"), ("marker", "b")]
        )),
        "invalid digit 8 after 0b"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args(
            "err-parse-invalid-digit-after-prefix",
            &[("ch", "8"), ("marker", "b")]
        )),
        "Ungültige Ziffer 8 nach 0b"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args("err-parse-expected-brace-found", &[("other", "x")])),
        "expected '{', found x"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-parse-expected-token-found",
            &[("what", "parameter name"), ("other", "Number(1.0)")]
        )),
        "expected parameter name, found Number(1.0)"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-parse-graph-domain-order",
            &[("low", "5.000"), ("high", "1.000")]
        )),
        "graph domain must run low to high, got 5.000 .. 1.000"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args("err-parse-points-out-of-range", &[("max", "1000")])),
        "`points` muss zwischen 1 und 1000 liegen"
    );
    // ticket #330: the name-taken errors interpolate both the name and
    // the existing kind; locales localise the kind with a select
    // expression over `$kind`, whose branches must agree with the
    // sentence around them.
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-constant-name-taken",
            &[("name", "f"), ("kind", "function")]
        )),
        "cannot define constant f: the name is already a function (this session already bound it; `reset` starts a fresh session, or rename the binding)"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args(
            "err-function-name-taken",
            &[("name", "m"), ("kind", "variable")]
        )),
        "Funktion m kann nicht definiert werden: der Name ist bereits eine Variable (diese Sitzung hat ihn bereits gebunden; `reset` startet eine neue Sitzung, oder benenne die Definition um)"
    );
    let fr = Localizer::resolve(Some("fr"), &[]);
    assert_eq!(
        strip_isolates(&fr.lookup_args(
            "err-constant-name-taken",
            &[("name", "c"), ("kind", "constant")]
        )),
        "impossible de définir la constante c : le nom est déjà une constante (cette session l'a déjà lié ; `reset` démarre une session neuve, ou renomme la liaison)"
    );
}

/// Ticket #330's acceptance case: an identifier error names the
/// identifier in every locale.
#[test]
fn identifier_errors_name_the_identifier_in_every_locale() {
    for locale in epher_i18n::SUPPORTED_LOCALES {
        let l = Localizer::resolve(Some(locale), &[]);
        let s = strip_isolates(&l.lookup_args("err-assign-to-constant", &[("name", "tax")]));
        assert!(s.contains("tax"), "{locale} drops the identifier: {s}");
        let s = strip_isolates(&l.lookup_args(
            "err-constant-name-taken",
            &[("name", "f"), ("kind", "function")],
        ));
        assert!(s.contains("f"), "{locale} drops the identifier: {s}");
    }
}

/// Every `key-hint-*` message the English catalog defines must exist in
/// every locale (ADR-0039): a keypad hint is an accessibility surface,
/// so a missing translation must fail a test, not fall back silently.
#[test]
fn keypad_hints_exist_in_every_locale() {
    let en = include_str!("../locales/en.ftl");
    let keys: Vec<&str> = en
        .lines()
        .filter_map(|l| l.split(' ').next())
        .filter(|k| k.starts_with("key-hint-"))
        .collect();
    assert!(keys.len() >= 100, "the hint catalog went missing");
    for locale in epher_i18n::SUPPORTED_LOCALES {
        let l = Localizer::resolve(Some(locale), &[]);
        for key in &keys {
            assert_ne!(l.lookup(key), *key, "{locale} is missing the hint {key}");
        }
    }
}

#[test]
fn placeholders_are_filled() {
    let l = Localizer::resolve(Some("en"), &[]);
    assert_eq!(
        strip_isolates(&l.lookup_args("saved", &[("name", "fib")])),
        "saved fib"
    );
    assert_eq!(
        strip_isolates(&l.lookup_args("no-definition", &[("name", "nope")])),
        "no definition for nope in this session"
    );
}

#[test]
fn detected_locales_negotiate_with_region_matching() {
    let l = Localizer::resolve(None, &["fr-FR".to_string(), "en".to_string()]);
    assert_eq!(l.locale(), "fr");
    assert_eq!(l.lookup("app-name"), "epher");
}

#[test]
fn unsupported_detected_locale_falls_back_to_english() {
    let l = Localizer::resolve(None, &["it".to_string()]);
    assert_eq!(l.locale(), "en");
}

#[test]
fn explicit_preference_wins_over_detection() {
    let l = Localizer::resolve(Some("ar"), &["en".to_string()]);
    assert_eq!(l.locale(), "ar");
}

#[test]
fn every_supported_locale_loads() {
    for locale in epher_i18n::SUPPORTED_LOCALES {
        let l = Localizer::resolve(Some(locale), &[]);
        assert_eq!(l.locale(), *locale);
        assert_eq!(l.lookup("app-name"), l.lookup("app-name")); // loads without panic
    }
}



