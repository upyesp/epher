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
/// a missing translation must fail a test, not fall back silently. Each
/// locale's `err-*` key set must EQUAL en's: a missing key and a stray
/// extra key both fail the comparison, with no total count to bump.
#[test]
fn error_keys_exist_in_every_locale() {
    let en_keys = err_keys(include_str!("../locales/en.ftl"));
    assert!(
        en_keys.contains(&"err-unknown-name"),
        "the error catalog went missing"
    );
    for locale in epher_i18n::SUPPORTED_LOCALES {
        let source = match *locale {
            "en" => include_str!("../locales/en.ftl"),
            "zh-CN" => include_str!("../locales/zh-CN.ftl"),
            "hi" => include_str!("../locales/hi.ftl"),
            "es" => include_str!("../locales/es.ftl"),
            "fr" => include_str!("../locales/fr.ftl"),
            "ar" => include_str!("../locales/ar.ftl"),
            "de" => include_str!("../locales/de.ftl"),
            "pt" => include_str!("../locales/pt.ftl"),
            other => unreachable!("unsupported locale {other}"),
        };
        let keys = err_keys(source);
        let missing: Vec<&str> = en_keys.difference(&keys).copied().collect();
        let extra: Vec<&str> = keys.difference(&en_keys).copied().collect();
        assert!(
            missing.is_empty() && extra.is_empty(),
            "{locale}'s err-* key set diverges from en: missing {missing:?}, extra {extra:?}"
        );
        let l = Localizer::resolve(Some(locale), &[]);
        for key in &en_keys {
            assert_ne!(l.lookup(key), *key, "{locale} is missing the error {key}");
        }
    }
}

/// The `err-*` keys one catalog file defines: the first token of every
/// top-level line, the way the catalogue tests have always read them.
fn err_keys(source: &str) -> std::collections::BTreeSet<&str> {
    source
        .lines()
        .filter_map(|l| l.split(' ').next())
        .filter(|k| k.starts_with("err-"))
        .collect()
}

/// The render helper's unknown-key edge (ADR-0098): `lookup_args`
/// answers a key no catalogue carries with the key itself, so the
/// helper falls back to the English text instead of rendering
/// `error: err-...`. A real translation never equals its key, which is
/// what makes the sentinel safe.
#[test]
fn an_unknown_key_renders_the_english_line() {
    let l = Localizer::resolve(Some("en"), &[]);
    assert_eq!(l.lookup("err-no-such-key"), "err-no-such-key");
    assert_eq!(
        epher_i18n::error_line(&l, Some("err-no-such-key"), &[], "unknown name: tax"),
        "error: unknown name: tax"
    );
    // a key every locale carries fills the catalogue message
    assert_eq!(
        strip_isolates(&epher_i18n::error_line(
            &l,
            Some("err-unknown-name"),
            &[("name", "tax".to_string())],
            "unused fallback"
        )),
        "error: unknown name: tax"
    );
    // a keyless error keeps the English Display line
    assert_eq!(
        epher_i18n::error_line(&l, None, &[], "division by zero"),
        "error: division by zero"
    );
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
    // ticket #332: the remaining Type clusters fill their placeholders;
    // one en+de case per distinct placeholder shape
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-type-expects-2-numbers-got-arguments",
            &[("name", "mean"), ("got", "1")]
        )),
        "mean expects 2 numbers, got 1 argument(s)"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args(
            "err-type-expects-2-numbers-got-arguments",
            &[("name", "mean"), ("got", "1")]
        )),
        "mean erwartet 2 Zahlen, erhalten 1 Argumente"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-type-expects-numbers-got",
            &[("name", "mean"), ("got", "Str(\"x\")")]
        )),
        "mean expects numbers, got Str(\"x\")"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args(
            "err-type-expects-numbers-got",
            &[("name", "mean"), ("got", "Str(\"x\")")]
        )),
        "mean erwartet Zahlen, erhalten Str(\"x\")"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-type-matrix-shapes-must-match",
            &[("ra", "1"), ("ca", "1"), ("rb", "1"), ("cb", "2")]
        )),
        "matrix shapes must match: 1x1 and 1x2"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args(
            "err-type-matrix-shapes-must-match",
            &[("ra", "1"), ("ca", "1"), ("rb", "1"), ("cb", "2")]
        )),
        "Matrixformen müssen übereinstimmen: 1×1 und 1×2"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-type-lists-have-different-lengths",
            &[("left", "2"), ("right", "1")]
        )),
        "lists have different lengths: 2 and 1"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-type-index-is-out-of-range-for-a-list",
            &[("i", "5"), ("len", "2")]
        )),
        "index 5 is out of range for a list of 2 element(s)"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args(
            "err-type-index-is-out-of-range-for-a-list",
            &[("i", "5"), ("len", "2")]
        )),
        "Index 5 liegt außerhalb des Bereichs für eine Liste mit 2 Elementen"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-type-quaternion-part-must-be-a-real-number",
            &[("part", "x"), ("other", "Str(\"a\")")]
        )),
        "quaternion's x part must be a real number, got Str(\"a\")"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-type-solve-needs-an-equation-in-one-bound-variable",
            &[("other", "y"), ("variable", "x"), ("unknowns", "x, y")]
        )),
        "solve needs an equation in one variable; y is not bound, so x is not the only unknown (x, y)"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args("err-type-break-outside-a-loop", &[])),
        "break outside a loop"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args("err-type-break-outside-a-loop", &[])),
        "break außerhalb einer Schleife"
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

// Ticket #334: the last prose carriers (Domain, Dimension, Io) fill
// their typed arguments like the rest of the catalogue.
#[test]
fn the_last_prose_carriers_fill_their_placeholders() {
    let en = Localizer::resolve(Some("en"), &[]);
    let de = Localizer::resolve(Some("de"), &[]);
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-domain-needs-sigma",
            &[("name", "normcdf"), ("sigma", "-1")]
        )),
        "normcdf needs sigma > 0, got -1"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args(
            "err-domain-needs-sigma",
            &[("name", "normcdf"), ("sigma", "-1")]
        )),
        "normcdf braucht sigma > 0, erhielt -1"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args("err-domain-of-an-empty-list", &[("name", "mean")])),
        "mean of an empty list"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args("err-domain-of-an-empty-list", &[("name", "mean")])),
        "mean einer leeren Liste"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-domain-no-solution-found",
            &[("name", "tvm_i"), ("lo", "-1.0000"), ("hi", "1.0000")]
        )),
        "tvm_i: no solution found between -1.0000 and 1.0000"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args(
            "err-domain-no-solution-found",
            &[("name", "tvm_i"), ("lo", "-1.0000"), ("hi", "1.0000")]
        )),
        "tvm_i: keine Lösung zwischen -1.0000 und 1.0000 gefunden"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args("err-domain-month-out-of-range", &[("m", "13")])),
        "month 13 is outside 1..12"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args("err-domain-month-out-of-range", &[("m", "13")])),
        "Monat 13 liegt außerhalb von 1..12"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args("err-domain-matrix-is-singular", &[])),
        "the matrix is singular"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args("err-domain-matrix-is-singular", &[])),
        "die Matrix ist singulär"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-dimension-cannot-add-or-subtract",
            &[("op", "add"), ("a", "5 m"), ("b", "3 s")]
        )),
        "cannot add 5 m and 3 s"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args(
            "err-dimension-cannot-add-or-subtract",
            &[("op", "add"), ("a", "5 m"), ("b", "3 s")]
        )),
        "kann 5 m und 3 s nicht addieren"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args(
            "err-dimension-cannot-convert",
            &[("v", "5 m"), ("unit", "s")]
        )),
        "cannot convert 5 m to s: the dimensions do not match"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args(
            "err-dimension-cannot-convert",
            &[("v", "5 m"), ("unit", "s")]
        )),
        "kann 5 m nicht in s umrechnen: die Dimensionen passen nicht zusammen"
    );
    assert_eq!(
        strip_isolates(&en.lookup_args("err-io", &[("error", "disk full")])),
        "disk full"
    );
    assert_eq!(
        strip_isolates(&de.lookup_args("err-io", &[("error", "disk full")])),
        "disk full"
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

/// One locale's catalog source, embedded like the crate embeds it.
fn catalog_source(locale: &str) -> &'static str {
    match locale {
        "en" => include_str!("../locales/en.ftl"),
        "zh-CN" => include_str!("../locales/zh-CN.ftl"),
        "hi" => include_str!("../locales/hi.ftl"),
        "es" => include_str!("../locales/es.ftl"),
        "fr" => include_str!("../locales/fr.ftl"),
        "ar" => include_str!("../locales/ar.ftl"),
        "de" => include_str!("../locales/de.ftl"),
        "pt" => include_str!("../locales/pt.ftl"),
        other => unreachable!("unsupported locale {other}"),
    }
}

/// The keys one catalog file defines with a prefix: the first token of
/// every top-level line, the way `err_keys` reads the error keys.
fn keys_with_prefix<'a>(source: &'a str, prefix: &str) -> std::collections::BTreeSet<&'a str> {
    source
        .lines()
        .filter_map(|l| l.split(' ').next())
        .filter(|k| k.starts_with(prefix))
        .collect()
}

/// The solar pane's own strings (issue #454, ADR-0107): the frame
/// presets' group label and band names, and the solar-specific hint.
/// The runtime falls back to English silently, so only the catalogs prove
/// the parity (every `solar3d-*` key of the English catalog, like the
/// errors above); and the solar hint must be its own message, not the
/// generic 3D hint it replaces (the solar pane has no rotation sliders
/// to talk about).
#[test]
fn solar3d_pane_keys_exist_in_every_locale() {
    const PRESET_KEYS: [&str; 5] = [
        "solar3d-presets-label",
        "solar3d-hint",
        "solar3d-band-inner",
        "solar3d-band-giants",
        "solar3d-band-all",
    ];
    let en_keys = keys_with_prefix(catalog_source("en"), "solar3d-");
    for key in PRESET_KEYS {
        assert!(en_keys.contains(key), "the English catalog lost {key}");
    }
    for locale in epher_i18n::SUPPORTED_LOCALES {
        let keys = keys_with_prefix(catalog_source(locale), "solar3d-");
        let missing: Vec<&str> = en_keys.difference(&keys).copied().collect();
        assert!(
            missing.is_empty(),
            "{locale} is missing the solar pane keys {missing:?}"
        );
        let l = Localizer::resolve(Some(locale), &[]);
        assert_ne!(
            strip_isolates(&l.lookup("solar3d-hint")),
            strip_isolates(&l.lookup("graph3d-hint")),
            "{locale}'s solar hint is the generic 3D hint"
        );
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

/// Every `solar3d-*` message the English catalog defines must exist in
/// every locale, as a set equal to en's (the `err-*` rule): the solar
/// pane's knob accessible name, hint and band labels are accessibility
/// and UI surfaces, so a missing translation must fail a test, not fall
/// back to English silently (ADR-0106).
#[test]
fn solar3d_messages_exist_in_every_locale() {
    let en_keys = solar3d_keys(include_str!("../locales/en.ftl"));
    assert!(
        en_keys.contains(&"solar3d-knob-label"),
        "the time knob's accessible name is a catalog key"
    );
    let en = Localizer::resolve(Some("en"), &[]);
    let en_knob = strip_isolates(&en.lookup("solar3d-knob-label"));
    assert_eq!(en_knob, "Time (Julian Date)", "the English accessible name");
    for locale in epher_i18n::SUPPORTED_LOCALES {
        let source = match *locale {
            "en" => include_str!("../locales/en.ftl"),
            "zh-CN" => include_str!("../locales/zh-CN.ftl"),
            "hi" => include_str!("../locales/hi.ftl"),
            "es" => include_str!("../locales/es.ftl"),
            "fr" => include_str!("../locales/fr.ftl"),
            "ar" => include_str!("../locales/ar.ftl"),
            "de" => include_str!("../locales/de.ftl"),
            "pt" => include_str!("../locales/pt.ftl"),
            other => unreachable!("unsupported locale {other}"),
        };
        let keys = solar3d_keys(source);
        let missing: Vec<&str> = en_keys.difference(&keys).copied().collect();
        let extra: Vec<&str> = keys.difference(&en_keys).copied().collect();
        assert!(
            missing.is_empty() && extra.is_empty(),
            "{locale}'s solar3d-* key set diverges from en: missing {missing:?}, extra {extra:?}"
        );
        let l = Localizer::resolve(Some(locale), &[]);
        let knob = strip_isolates(&l.lookup("solar3d-knob-label"));
        assert!(
            !knob.is_empty() && knob != "solar3d-knob-label",
            "{locale} is missing the knob name"
        );
        // A real translation, not the English line copied over.
        assert!(
            *locale == "en" || knob != en_knob,
            "{locale} carries the English knob name untranslated: {knob:?}"
        );
    }
}

/// The `solar3d-*` keys one catalog file defines: the first token of
/// every top-level line, read the way `err_keys` reads the errors.
fn solar3d_keys(source: &str) -> std::collections::BTreeSet<&str> {
    source
        .lines()
        .filter_map(|l| l.split(' ').next())
        .filter(|k| k.starts_with("solar3d-"))
        .collect()
}
