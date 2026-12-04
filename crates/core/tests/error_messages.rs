//! The error message mechanism (ADR-0098): a core evaluation error
//! carries a stable message key plus typed arguments beside its English
//! Display. Display stays the one true English text for logs, piping,
//! and the CLI; frontends render keyed errors through their Localizer.

use epher_core::{eval, parse, Env, EpherError, Session};

/// Evaluate source text, returning the evaluation error (ticket #331's
/// cluster tests drive the real raise sites).
fn eval_err(src: &str) -> EpherError {
    let expr = parse(src).expect("parse");
    eval(&expr, &Env::default()).expect_err("eval error")
}

#[test]
fn unknown_name_carries_a_message_key_and_its_argument() {
    let e = EpherError::UnknownName("tax".to_string());
    assert_eq!(e.message_key(), Some("err-unknown-name"));
    assert_eq!(e.message_args(), vec![("name", "tax".to_string())]);
}

#[test]
fn display_stays_english() {
    let e = EpherError::UnknownName("tax".to_string());
    assert_eq!(e.to_string(), "unknown name: tax");
}

#[test]
fn a_variant_without_a_key_yet_reports_none() {
    // The prose-carrying variants gain their keys in the localisation
    // tickets; until then every renderer falls back to Display.
    let e = EpherError::Type("expected a number".into());
    assert_eq!(e.message_key(), None);
    assert!(e.message_args().is_empty());
}

// The numeric Type cluster (ticket #331): promotion, conversion,
// comparison, and negation messages carry a key and typed arguments
// beside their byte-identical English Display.
#[test]
fn a_failed_promotion_names_the_value_and_its_key() {
    let e = eval_err("1e999 + dec(0.5)");
    assert_eq!(e.message_key(), Some("err-type-cannot-promote-decimal"));
    assert_eq!(e.message_args(), vec![("value", "inf".to_string())]);
    // Display stays the one true English text, byte for byte.
    assert_eq!(e.to_string(), "type error: cannot promote inf to a decimal");
}

#[test]
fn a_failed_rational_promotion_names_the_value_and_its_key() {
    let e = eval_err("1e999 + frac(1, 3)");
    assert_eq!(e.message_key(), Some("err-type-cannot-promote-rational"));
    assert_eq!(e.message_args(), vec![("value", "inf".to_string())]);
    assert_eq!(
        e.to_string(),
        "type error: cannot promote inf to a rational"
    );
}

#[test]
fn a_failed_big_promotion_names_the_value_and_its_key() {
    // the b side of the promotion: the float arrives on the right
    let e = eval_err("big(1) + 1e999");
    assert_eq!(e.message_key(), Some("err-type-cannot-promote-big"));
    assert_eq!(e.message_args(), vec![("value", "inf".to_string())]);
    assert_eq!(e.to_string(), "type error: cannot promote inf to big");
}

#[test]
fn a_failed_decimal_conversion_names_the_value_and_its_key() {
    let e = eval_err("dec(1e999)");
    assert_eq!(e.message_key(), Some("err-type-cannot-convert-decimal"));
    assert_eq!(e.message_args(), vec![("value", "inf".to_string())]);
    assert_eq!(e.to_string(), "type error: cannot convert inf to a decimal");
}

#[test]
fn a_failed_big_conversion_names_the_value_and_its_key() {
    let e = eval_err("big(1e999)");
    assert_eq!(e.message_key(), Some("err-type-cannot-convert-big"));
    assert_eq!(e.message_args(), vec![("value", "inf".to_string())]);
    assert_eq!(e.to_string(), "type error: cannot convert inf to big");
}

#[test]
fn a_failed_negation_names_the_value_and_its_key() {
    let e = eval_err("-\"abc\"");
    assert_eq!(e.message_key(), Some("err-type-cannot-negate"));
    assert_eq!(
        e.message_args(),
        vec![("value", "Str(\"abc\")".to_string())]
    );
    assert_eq!(e.to_string(), "type error: cannot negate Str(\"abc\")");
}

#[test]
fn a_failed_unit_conversion_names_the_value_and_the_unit() {
    let e = eval_err("\"abc\" in m");
    assert_eq!(e.message_key(), Some("err-type-cannot-convert-unit"));
    assert_eq!(
        e.message_args(),
        vec![
            ("value", "Str(\"abc\")".to_string()),
            ("unit", "m".to_string())
        ]
    );
    assert_eq!(
        e.to_string(),
        "type error: cannot convert Str(\"abc\") to m"
    );
}

#[test]
fn a_quaternion_order_comparison_says_there_is_no_order() {
    let e = eval_err("j > k");
    assert_eq!(e.message_key(), Some("err-type-quaternion-no-order"));
    assert!(e.message_args().is_empty());
    assert_eq!(
        e.to_string(),
        "type error: quaternions have no order; compare them with == or !="
    );
}

#[test]
fn a_quaternion_compared_with_something_else_names_it() {
    let e = eval_err("j > 3");
    assert_eq!(e.message_key(), Some("err-type-cannot-compare-quaternion"));
    assert_eq!(e.message_args(), vec![("value", "3".to_string())]);
    assert_eq!(
        e.to_string(),
        "type error: cannot compare a quaternion with 3: quaternions only compare with quaternions"
    );
}

#[test]
fn a_comparison_of_incomparable_values_names_both() {
    // NaN against a rational: the ordering lookup itself fails
    let e = eval_err("(0 * 1e999) < frac(1, 3)");
    assert_eq!(e.message_key(), Some("err-type-cannot-compare-two"));
    assert_eq!(
        e.message_args(),
        vec![
            ("left", "Float(NaN)".to_string()),
            (
                "right",
                "Rational(Ratio { numer: 1, denom: 3 })".to_string()
            )
        ]
    );
    assert_eq!(
        e.to_string(),
        "type error: cannot compare Float(NaN) and Rational(Ratio { numer: 1, denom: 3 })"
    );
}

#[test]
fn a_comparison_of_nonnumeric_values_names_the_value() {
    // ordering a list has no numeric reading at all
    let e = eval_err("{1, 2} < {3, 4}");
    assert_eq!(e.message_key(), Some("err-type-cannot-compare"));
    assert_eq!(
        e.message_args(),
        vec![("value", "List([Float(1.0), Float(2.0)])".to_string())]
    );
    assert_eq!(
        e.to_string(),
        "type error: cannot compare List([Float(1.0), Float(2.0)])"
    );
}

#[test]
fn a_session_without_a_renderer_keeps_the_english_display_line() {
    let mut session = Session::new();
    assert_eq!(session.submit("tax"), "error: unknown name: tax");
}

#[test]
fn an_installed_renderer_owns_the_error_line() {
    let mut session = Session::new();
    session.set_error_renderer(Some(Box::new(|e| match e.message_key() {
        Some(key) => {
            let args = e
                .message_args()
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join(",");
            format!("error: [{key} {args}]")
        }
        None => format!("error: {e}"),
    })));
    assert_eq!(session.submit("tax"), "error: [err-unknown-name name=tax]");
}

#[test]
fn the_renderer_reaches_every_submit_path() {
    // submit_all (single and multi-statement entries) and submit_quiet
    // each flatten errors; the renderer must own all of them.
    let mut session = Session::new();
    session.set_error_renderer(Some(Box::new(|e| match e.message_key() {
        Some(key) => format!("error: [{key}]"),
        None => format!("error: {e}"),
    })));
    assert_eq!(session.submit_all("tax"), "error: [err-unknown-name]");
    // a multi-statement script stops at the error, and the error goes
    // through the renderer too
    assert_eq!(session.submit_all("1\ntax"), "error: [err-unknown-name]");
    assert_eq!(session.submit_entry("1\ntax"), "error: [err-unknown-name]");
    assert_eq!(session.submit_quiet("tax"), "error: [err-unknown-name]");
    assert_eq!(session.submit_entry("tax"), "error: [err-unknown-name]");
    assert_eq!(session.submit("tax"), "error: [err-unknown-name]");
}
