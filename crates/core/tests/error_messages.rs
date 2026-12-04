//! The error message mechanism (ADR-0098): a core evaluation error
//! carries a stable message key plus typed arguments beside its English
//! Display. Display stays the one true English text for logs, piping,
//! and the CLI; frontends render keyed errors through their Localizer.

use epher_core::{EpherError, Session};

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
    let e = EpherError::Type("expected a number".to_string());
    assert_eq!(e.message_key(), None);
    assert!(e.message_args().is_empty());
}

#[test]
fn io_stays_keyless_for_now() {
    // Io's payload is free-form prose like the Type carrier; it gains
    // its key with the prose batches, not with the structured ones.
    let e = EpherError::Io("disk full".to_string());
    assert_eq!(e.message_key(), None);
    assert!(e.message_args().is_empty());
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

// --- The remaining structured variants (ticket #330) ---

#[test]
fn the_assignment_guards_carry_keys_and_the_name_argument() {
    let e = EpherError::AssignToConstant("pi".to_string());
    assert_eq!(e.message_key(), Some("err-assign-to-constant"));
    assert_eq!(e.message_args(), vec![("name", "pi".to_string())]);

    let e = EpherError::AssignToFunction("sin".to_string());
    assert_eq!(e.message_key(), Some("err-assign-to-function"));
    assert_eq!(e.message_args(), vec![("name", "sin".to_string())]);

    let e = EpherError::ImaginaryReserved;
    assert_eq!(e.message_key(), Some("err-imaginary-reserved"));
    assert!(e.message_args().is_empty());

    let e = EpherError::QuaternionUnitReserved("j".to_string());
    assert_eq!(e.message_key(), Some("err-quaternion-unit-reserved"));
    assert_eq!(e.message_args(), vec![("name", "j".to_string())]);
}

#[test]
fn the_already_defined_guards_carry_keys_and_the_name_argument() {
    let e = EpherError::ConstantAlreadyDefined("x".to_string());
    assert_eq!(e.message_key(), Some("err-constant-already-defined"));
    assert_eq!(e.message_args(), vec![("name", "x".to_string())]);

    let e = EpherError::FunctionAlreadyDefined("g".to_string());
    assert_eq!(e.message_key(), Some("err-function-already-defined"));
    assert_eq!(e.message_args(), vec![("name", "g".to_string())]);
}

#[test]
fn the_name_taken_errors_carry_the_name_and_the_existing_kind() {
    // The kind is the raw English kind word (`variable`, `function`,
    // `constant`); locales localise it in the catalogue with a select
    // expression over `$kind`, so core stays free of locale knowledge.
    let e = EpherError::ConstantNameTaken("f".to_string(), "function");
    assert_eq!(e.message_key(), Some("err-constant-name-taken"));
    assert_eq!(
        e.message_args(),
        vec![("name", "f".to_string()), ("kind", "function".to_string())]
    );

    let e = EpherError::FunctionNameTaken("m".to_string(), "variable");
    assert_eq!(e.message_key(), Some("err-function-name-taken"));
    assert_eq!(
        e.message_args(),
        vec![("name", "m".to_string()), ("kind", "variable".to_string())]
    );
}

#[test]
fn the_budget_errors_carry_keys_without_arguments() {
    assert_eq!(
        EpherError::ZeroDivision.message_key(),
        Some("err-zero-division")
    );
    assert!(EpherError::ZeroDivision.message_args().is_empty());
    assert_eq!(EpherError::StepLimit.message_key(), Some("err-step-limit"));
    assert!(EpherError::StepLimit.message_args().is_empty());
}

#[test]
fn display_stays_english_for_the_structured_variants() {
    assert_eq!(EpherError::ZeroDivision.to_string(), "division by zero");
    assert_eq!(EpherError::StepLimit.to_string(), "step limit exceeded");
    assert_eq!(
        EpherError::AssignToConstant("pi".to_string()).to_string(),
        "cannot assign to constant pi"
    );
    assert_eq!(
        EpherError::AssignToFunction("sin".to_string()).to_string(),
        "cannot assign to function sin"
    );
    assert_eq!(
        EpherError::ImaginaryReserved.to_string(),
        "cannot assign to i: that name is the imaginary unit"
    );
    assert_eq!(
        EpherError::QuaternionUnitReserved("j".to_string()).to_string(),
        "cannot assign to j: that name is the quaternion unit"
    );
    assert_eq!(
        EpherError::ConstantAlreadyDefined("x".to_string()).to_string(),
        "constant already defined: x"
    );
    assert_eq!(
        EpherError::FunctionAlreadyDefined("g".to_string()).to_string(),
        "function already defined: g"
    );
    assert_eq!(
        EpherError::ConstantNameTaken("f".to_string(), "function").to_string(),
        "cannot define constant f: the name is already a function (this session already bound it; `reset` starts a fresh session, or rename the binding)"
    );
    assert_eq!(
        EpherError::FunctionNameTaken("m".to_string(), "variable").to_string(),
        "cannot define function m: the name is already a variable (this session already bound it; `reset` starts a fresh session, or rename the definition)"
    );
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
