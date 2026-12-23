//! The error message mechanism (ADR-0098): a core evaluation error
//! carries a stable message key plus typed arguments beside its English
//! Display. Display stays the one true English text for logs, piping,
//! and the CLI; frontends render keyed errors through their Localizer.

use epher_core::{
    eval, graph, parse, parse_latex, parse_script, Env, EpherError, KeyedMessage, Session,
};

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
fn every_variant_reports_a_message_key() {
    // The interim retires with ticket #334: the prose constructors
    // From<String>/From<&'static str> are gone, so no variant can be
    // built carrying formatted English prose as data. Each of the
    // sixteen variants answers with its catalogue key, and the
    // renderer's Display fallback stays a seam, never a reachable
    // path.
    let errors: Vec<EpherError> = vec![
        EpherError::Parse(KeyedMessage::new("err-parse-pin", "p", vec![])),
        EpherError::Type(KeyedMessage::new("err-type-pin", "t", vec![])),
        EpherError::UnknownName("tax".to_string()),
        EpherError::Domain(KeyedMessage::new("err-domain-pin", "d", vec![])),
        EpherError::Dimension(KeyedMessage::new("err-dimension-pin", "m", vec![])),
        EpherError::ZeroDivision,
        EpherError::StepLimit,
        EpherError::AssignToConstant("c".to_string()),
        EpherError::AssignToFunction("f".to_string()),
        EpherError::ImaginaryReserved,
        EpherError::QuaternionUnitReserved("k".to_string()),
        EpherError::ConstantAlreadyDefined("c".to_string()),
        EpherError::ConstantNameTaken("c".to_string(), "constant"),
        EpherError::FunctionAlreadyDefined("f".to_string()),
        EpherError::FunctionNameTaken("f".to_string(), "function"),
        EpherError::Io(KeyedMessage::new(
            "err-io",
            "{error}",
            vec![("error", "x".to_string())],
        )),
    ];
    for e in &errors {
        assert!(e.message_key().is_some(), "{e:?} reports no key");
    }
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

// The last prose carriers (ticket #334): Domain, Dimension, and Io
// hold keyed messages like the rest, beside their byte-identical
// English Display.
#[test]
fn a_domain_error_carries_its_key_and_stays_english() {
    let e = eval_err("inv([[1, 2], [2, 4]])");
    assert_eq!(e.message_key(), Some("err-domain-matrix-is-singular"));
    assert!(e.message_args().is_empty());
    assert_eq!(e.to_string(), "domain error: the matrix is singular");
}

#[test]
fn a_dimension_error_carries_its_key_and_stays_english() {
    let e = eval_err("5 m + 3 s");
    assert_eq!(
        e.message_key(),
        Some("err-dimension-cannot-add-or-subtract")
    );
    assert_eq!(
        e.message_args(),
        vec![
            ("op", "add".to_string()),
            ("a", "5 m".to_string()),
            ("b", "3 s".to_string()),
        ]
    );
    assert_eq!(e.to_string(), "dimension error: cannot add 5 m and 3 s");
}

#[test]
fn an_io_error_carries_its_key() {
    let e = EpherError::Io(KeyedMessage::new(
        "err-io",
        "{error}",
        vec![("error", "disk full".to_string())],
    ));
    assert_eq!(e.message_key(), Some("err-io"));
    assert_eq!(e.message_args(), vec![("error", "disk full".to_string())]);
    // Display stays the one true English text, byte for byte.
    assert_eq!(e.to_string(), "io error: disk full");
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
// The Parse cluster (ticket #333): the tokenizer, the parser, and the
// graph/table/data-plot command parsers carry a key and typed
// arguments beside their byte-identical English Display. Spans are
// untouched: the SpannedError wrapper travels exactly as before.
#[test]
fn an_unexpected_character_names_the_character_and_its_key() {
    let e = parse("1 $ 2").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-unexpected-character"));
    assert_eq!(e.message_args(), vec![("other", "'$'".to_string())]);
    assert_eq!(e.to_string(), "parse error: unexpected character: '$'");
}

#[test]
fn a_bad_prefixed_digit_names_the_digit_and_the_prefix() {
    let e = parse("0b8").unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-parse-invalid-digit-after-prefix")
    );
    assert_eq!(
        e.message_args(),
        vec![("ch", "8".to_string()), ("marker", "b".to_string())]
    );
    assert_eq!(e.to_string(), "parse error: invalid digit 8 after 0b");
}

#[test]
fn missing_prefixed_digits_ask_for_digits() {
    let e = parse("0b + 1").unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-parse-expected-digits-after-prefix")
    );
    assert_eq!(e.message_args(), vec![("marker", "b".to_string())]);
    assert_eq!(e.to_string(), "parse error: expected digits after 0b");
}

#[test]
fn a_truncated_expression_says_the_input_ended() {
    let e = parse("1 +").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-unexpected-end-of-input"));
    assert!(e.message_args().is_empty());
    assert_eq!(e.to_string(), "parse error: unexpected end of input");
}

#[test]
fn trailing_input_after_an_expression_is_reported() {
    let e = parse("1 2").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-unexpected-trailing-input"));
    assert!(e.message_args().is_empty());
    assert_eq!(e.to_string(), "parse error: unexpected trailing input");
}

#[test]
fn statements_separated_without_a_separator_are_reported() {
    let e = parse_script("1 2").unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-parse-expected-statement-separator")
    );
    assert!(e.message_args().is_empty());
    assert_eq!(
        e.to_string(),
        "parse error: expected ';' or a newline between statements"
    );
}

#[test]
fn an_unterminated_block_comment_is_named() {
    let e = parse("1 /* oops").unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-parse-unterminated-block-comment")
    );
    assert!(e.message_args().is_empty());
    assert_eq!(
        e.to_string(),
        "parse error: unterminated block comment: expected */"
    );
}

#[test]
fn an_unknown_string_escape_names_the_escape() {
    let e = parse_script("s = \"a\\db\"").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-unknown-string-escape"));
    assert_eq!(e.message_args(), vec![("other", "d".to_string())]);
    assert_eq!(
        e.to_string(),
        "parse error: unknown escape \\d in a string: the escapes are \\n, \\t, \\r and \\\\"
    );
}

#[test]
fn a_string_that_ends_on_a_backslash_is_reported() {
    let e = parse_script("\"abc\\").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-string-lone-backslash"));
    assert!(e.message_args().is_empty());
    assert_eq!(
        e.to_string(),
        "parse error: a string ends on a lone backslash"
    );
}

#[test]
fn an_unterminated_string_is_reported() {
    let e = parse_script("\"abc").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-unterminated-string"));
    assert!(e.message_args().is_empty());
    assert_eq!(
        e.to_string(),
        "parse error: unterminated string: a literal needs its closing quote"
    );
}

#[test]
fn an_unsupported_latex_command_names_the_command() {
    let e = parse_latex("\\foo{1}").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-unsupported-latex-command"));
    assert_eq!(e.message_args(), vec![("cmd", "foo".to_string())]);
    assert_eq!(
        e.to_string(),
        "parse error: unsupported LaTeX command: \\foo"
    );
}

#[test]
fn a_latex_group_needs_its_opening_brace() {
    let e = parse_latex("{x}").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-expected-brace-found"));
    assert_eq!(e.message_args(), vec![("other", "x".to_string())]);
    assert_eq!(e.to_string(), "parse error: expected '{', found x");
    let e = parse_latex("{").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-expected-brace"));
    assert!(e.message_args().is_empty());
    assert_eq!(e.to_string(), "parse error: expected '{'");
    let e = parse_latex("{{1").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-unbalanced-braces-latex"));
    assert!(e.message_args().is_empty());
    assert_eq!(e.to_string(), "parse error: unbalanced braces in LaTeX");
}

#[test]
fn a_do_body_needs_its_end() {
    // a `def`'s block body (`def g() do ... end`): the `do` is consumed,
    // the `end` never comes
    let e = parse_script("def g() do 1 + 2").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-unterminated-do-block"));
    assert!(e.message_args().is_empty());
    assert_eq!(
        e.to_string(),
        "parse error: unterminated block: a `do` body needs its `end`"
    );
}

#[test]
fn a_do_body_separator_must_be_semicolon_or_end() {
    let e = parse_script("def g() do 1 2 end").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-expected-separator-or-end"));
    assert_eq!(e.message_args(), vec![("other", "Number(2.0)".to_string())]);
    assert_eq!(
        e.to_string(),
        "parse error: expected ';' or 'end' in a do body, found Number(2.0)"
    );
}

// The destructuring pattern's own errors (holds-names, end of input,
// comma-or-brace) are defensive: the pattern grammar is tried first and
// rewound on any deviation, so through parse_script they never surface.
// No dedicated trigger exists; the conversion keeps them keyed anyway.

#[test]
fn a_keyword_position_names_the_keyword_and_the_found_token() {
    let e = parse("if 1 then 2 3").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-expected-keyword-found"));
    assert_eq!(
        e.message_args(),
        vec![
            ("kw", "else".to_string()),
            ("other", "Number(3.0)".to_string())
        ]
    );
    assert_eq!(
        e.to_string(),
        "parse error: expected 'else', found Number(3.0)"
    );
}

#[test]
fn a_named_expectation_names_what_and_the_found_token() {
    let e = parse_script("def f(1) = 2").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-expected-token-found"));
    assert_eq!(
        e.message_args(),
        vec![
            ("what", "parameter name".to_string()),
            ("other", "Number(1.0)".to_string())
        ]
    );
    assert_eq!(
        e.to_string(),
        "parse error: expected parameter name, found Number(1.0)"
    );
}

#[test]
fn a_call_argument_list_rejects_a_stray_token() {
    let e = parse("f(x 1)").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-expected-comma-or-paren"));
    assert_eq!(e.message_args(), vec![("other", "Number(1.0)".to_string())]);
    assert_eq!(
        e.to_string(),
        "parse error: expected ',' or ')', found Number(1.0)"
    );
}

#[test]
fn a_group_needs_its_closing_paren() {
    let e = parse("(1 2)").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-expected-paren-found"));
    assert_eq!(e.message_args(), vec![("other", "Number(2.0)".to_string())]);
    assert_eq!(
        e.to_string(),
        "parse error: expected ')', found Number(2.0)"
    );
}

#[test]
fn unit_errors_name_the_unit_and_the_found_token() {
    let e = parse("1 m in 3").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-expected-unit"));
    assert_eq!(
        e.message_args(),
        vec![("other", "Some(Number(3.0))".to_string())]
    );
    assert_eq!(
        e.to_string(),
        "parse error: expected a unit after the conversion, found Some(Number(3.0))"
    );
    let e = parse("1 m in zz").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-unknown-unit"));
    assert_eq!(e.message_args(), vec![("name", "zz".to_string())]);
    assert_eq!(e.to_string(), "parse error: unknown unit 'zz'");
}

#[test]
fn unit_powers_must_be_whole_numbers() {
    let e = parse("1 m^2.5").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-expected-unit-power"));
    assert_eq!(
        e.message_args(),
        vec![("other", "Some(Number(2.5))".to_string())]
    );
    assert_eq!(
        e.to_string(),
        "parse error: expected a whole-number power after the unit, found Some(Number(2.5))"
    );
    let e = parse("1 m in m^2.5").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-expected-unit-power-inner"));
    assert_eq!(
        e.to_string(),
        "parse error: expected a whole-number power in the unit, found Some(Number(2.5))"
    );
}

#[test]
fn matrix_literals_need_rows_and_elements() {
    let e = parse("[]").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-matrix-needs-rows"));
    assert!(e.message_args().is_empty());
    assert_eq!(
        e.to_string(),
        "parse error: a matrix needs rows: [[1, 2], [3, 4]]"
    );
    let e = parse("[[]]").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-matrix-row-empty"));
    assert_eq!(
        e.to_string(),
        "parse error: a matrix row needs at least one element"
    );
}

#[test]
fn matrix_rows_reject_a_stray_token() {
    let e = parse("[[1 2]]").unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-parse-expected-comma-or-bracket-row")
    );
    assert_eq!(
        e.to_string(),
        "parse error: expected ',' or ']' in the row, found Number(2.0)"
    );
    let e = parse("[[1] [2]]").unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-parse-expected-comma-or-bracket-rows")
    );
    assert_eq!(
        e.to_string(),
        "parse error: expected ',' or ']' between rows, found LBracket"
    );
}

#[test]
fn list_literals_reject_a_stray_token_and_the_input_end() {
    let e = parse("{1 2}").unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-parse-expected-comma-or-brace-list")
    );
    assert_eq!(
        e.to_string(),
        "parse error: expected ',' or '}' in the list, found Number(2.0)"
    );
    let e = parse("{1").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-unexpected-end-list"));
    assert_eq!(
        e.to_string(),
        "parse error: unexpected end of input in the list"
    );
}

#[test]
fn a_primary_position_rejects_a_stray_token() {
    let e = parse(")").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-expected-number-found"));
    assert_eq!(e.message_args(), vec![("other", "RParen".to_string())]);
    assert_eq!(
        e.to_string(),
        "parse error: expected a number, found RParen"
    );
}

#[test]
fn an_empty_graph_command_is_reported() {
    let e = graph::parse_graph_source("").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-empty-graph-command"));
    assert!(e.message_args().is_empty());
    assert_eq!(e.to_string(), "parse error: empty graph command");
}

#[test]
fn a_reversed_graph_domain_is_reported_with_the_bounds() {
    let e = graph::parse_graph_source("sin(x) from 5 to 1").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-graph-domain-order"));
    assert_eq!(
        e.message_args(),
        vec![("low", "5.000".to_string()), ("high", "1.000".to_string())]
    );
    assert_eq!(
        e.to_string(),
        "parse error: graph domain must run low to high, got 5.000 .. 1.000"
    );
}

#[test]
fn table_points_must_be_a_whole_number_in_range() {
    let e = graph::parse_table_source("x^2 points 2.5").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-points-whole-number"));
    assert_eq!(e.message_args(), vec![("n", "2.5".to_string())]);
    assert_eq!(
        e.to_string(),
        "parse error: `points 2.5` needs a whole number"
    );
    let e = graph::parse_table_source("x^2 points 5000").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-points-out-of-range"));
    assert_eq!(e.message_args(), vec![("max", "1000".to_string())]);
    assert_eq!(
        e.to_string(),
        "parse error: `points` must be between 1 and 1000"
    );
}

#[test]
fn an_unknown_scatter_model_is_reported() {
    let e = graph::sample_data_plot("scatter {1, 2}, {3, 4}, wobble", &Env::default()).unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-unknown-scatter-model"));
    assert!(e.message_args().is_empty());
    assert_eq!(
        e.to_string(),
        "parse error: the scatter model is one of linreg, quadreg, expreg, powreg, logreg"
    );
}

// ===== The remaining Type clusters (ticket #332): arithmetic and
// combine, matrix, string, graph, function arity, control flow, and
// the long tail. Every Type payload carries a key plus typed
// arguments; Display stays byte-identical. =====
#[test]
fn an_arity_mismatch_names_the_count() {
    let e = eval_err("substr(\"a\", 1, 1, 1)");
    assert_eq!(
        e.message_key(),
        Some("err-type-substr-expects-a-string-a-start-and-an-optional-length")
    );
    assert_eq!(e.message_args(), vec![("got", "4".to_string())]);
    assert_eq!(
        e.to_string(),
        "type error: substr expects a string, a start, and an optional length, got 4 argument(s)"
    );
}

#[test]
fn a_one_argument_builtin_names_what_it_got() {
    let e = eval_err("arg()");
    assert_eq!(
        e.message_key(),
        Some("err-type-expects-1-argument-got-arguments")
    );
    assert_eq!(
        e.message_args(),
        vec![("name", "arg".to_string()), ("got", "0".to_string())]
    );
    assert_eq!(
        e.to_string(),
        "type error: arg expects 1 argument, got 0 argument(s)"
    );
}

#[test]
fn a_non_numeric_list_element_is_named_as_data() {
    let e = eval_err("mean(\"x\")");
    assert_eq!(e.message_key(), Some("err-type-expects-numbers-got"));
    assert_eq!(
        e.message_args(),
        vec![
            ("name", "mean".to_string()),
            ("got", "Str(\"x\")".to_string())
        ]
    );
    assert_eq!(
        e.to_string(),
        "type error: mean expects numbers, got Str(\"x\")"
    );
}

#[test]
fn a_non_numeric_scalar_argument_is_named() {
    let e = eval_err("log2(j)");
    assert_eq!(e.message_key(), Some("err-type-expects-a-number-got"));
    assert_eq!(
        e.message_args(),
        vec![("name", "log2".to_string()), ("got", "j".to_string())]
    );
    assert_eq!(e.to_string(), "type error: log2 expects a number, got j");
}

#[test]
fn mismatched_matrix_shapes_name_both() {
    let e = eval_err("[[1]] + [[1, 2]]");
    assert_eq!(e.message_key(), Some("err-type-matrix-shapes-must-match"));
    assert_eq!(
        e.message_args(),
        vec![
            ("ra", "1".to_string()),
            ("ca", "1".to_string()),
            ("rb", "1".to_string()),
            ("cb", "2".to_string())
        ]
    );
    assert_eq!(
        e.to_string(),
        "type error: matrix shapes must match: 1x1 and 1x2"
    );
}

#[test]
fn a_matrix_product_names_the_inner_dimensions() {
    let e = eval_err("[[1, 2]] * [[1]]");
    assert_eq!(
        e.message_key(),
        Some("err-type-matrix-product-needs-matching-inner-dimensions")
    );
    assert_eq!(
        e.message_args(),
        vec![("ca", "2".to_string()), ("rb", "1".to_string())]
    );
    assert_eq!(
        e.to_string(),
        "type error: matrix product needs 2 columns in A and 1 rows in B"
    );
}

#[test]
fn string_arithmetic_names_the_operator_it_lacks() {
    let e = eval_err("\"abc\" * 2");
    assert_eq!(
        e.message_key(),
        Some("err-type-strings-only-support-concatenation")
    );
    assert!(e.message_args().is_empty());
    assert_eq!(
        e.to_string(),
        "type error: strings only support + (concatenation)"
    );
}

#[test]
fn control_flow_outside_its_block_carries_its_own_key() {
    // `break` is a statement, so the assertion drives the session and
    // reads the payload through the renderer seam
    let mut session = Session::new();
    session.set_error_renderer(Some(Box::new(|e| match e.message_key() {
        Some(key) => format!("error: {key}|{e}"),
        None => format!("error: {e}"),
    })));
    let out = session.submit("break");
    assert_eq!(
        out,
        "error: err-type-break-outside-a-loop|type error: break outside a loop"
    );
}

#[test]
fn a_non_boolean_condition_names_what_it_got() {
    // `if` is a statement, so the assertion drives the session
    let mut session = Session::new();
    session.set_error_renderer(Some(Box::new(|e| {
        let args = e
            .message_args()
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(",");
        format!("error: {}|{}|{e}", e.message_key().unwrap_or("NONE"), args)
    })));
    let out = session.submit("if 1 then 2");
    assert_eq!(
        out,
        "error: err-type-if-condition-must-be-a-boolean-got|other=Float(1.0)|type error: if condition must be a boolean, got Float(1.0)"
    );
}

#[test]
fn an_out_of_range_index_names_the_bounds() {
    let e = eval_err("{1, 2}[5]");
    assert_eq!(
        e.message_key(),
        Some("err-type-index-is-out-of-range-for-a-list")
    );
    assert_eq!(
        e.message_args(),
        vec![("i", "5".to_string()), ("len", "2".to_string())]
    );
    assert_eq!(
        e.to_string(),
        "type error: index 5 is out of range for a list of 2 element(s)"
    );
}

#[test]
fn the_solver_names_the_unbound_variables() {
    // `solve` is a statement, so the assertion drives the session
    let mut session = Session::new();
    session.set_error_renderer(Some(Box::new(|e| {
        let args = e
            .message_args()
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(",");
        format!("error: {}|{}|{e}", e.message_key().unwrap_or("NONE"), args)
    })));
    let out = session.submit("solve x + y == 9");
    assert_eq!(
        out,
        "error: err-type-solve-needs-an-equation-in-one-bound-variable|other=y,variable=x,unknowns=x, y|type error: solve needs an equation in one variable; y is not bound, so x is not the only unknown (x, y)"
    );
}

#[test]
fn the_factorial_operator_names_its_operand() {
    let e = eval_err("5.5!");
    assert_eq!(
        e.message_key(),
        Some("err-type-factorial-expects-integers-got")
    );
    assert_eq!(e.message_args(), vec![("x", "5.5".to_string())]);
    assert_eq!(e.to_string(), "type error: ! expects integers, got 5.5");
}

#[test]
fn the_matrix_exponent_names_the_shift_size() {
    let e = eval_err("1 << 10^100");
    assert_eq!(e.message_key(), Some("err-type-shift-amount-too-large"));
    let (name, value) = &e.message_args()[0];
    assert_eq!(*name, "b");
    assert!(value.starts_with("100000000000000001590289110"), "{value}");
}

#[test]
fn a_finance_builtin_names_its_shape_with_an_example() {
    let e = eval_err("npv(0.1)");
    assert_eq!(
        e.message_key(),
        Some("err-type-expects-rate-and-cash-flow-list-like-npv")
    );
    assert_eq!(e.message_args(), vec![("name", "npv".to_string())]);
    assert_eq!(
        e.to_string(),
        "type error: npv expects a rate and a cash-flow list, like npv(0.1, {-100, 60, 60})"
    );
}

#[test]
fn a_quaternion_component_names_the_part() {
    let e = eval_err("quaternion(1, \"x\", 2, 3)");
    assert_eq!(
        e.message_key(),
        Some("err-type-quaternion-part-must-be-a-real-number")
    );
    assert_eq!(
        e.message_args(),
        vec![("part", "x".to_string()), ("other", "x".to_string())]
    );
    assert_eq!(
        e.to_string(),
        "type error: quaternion's x part must be a real number, got x"
    );
}

/// The session-level sweep: every Type error a script can raise renders
/// through a key (ticket #332's "payloads carry only data"). The
/// renderer seam exposes the payload, so statements and expressions
/// assert alike.
#[test]
fn every_type_error_the_session_can_raise_carries_a_key() {
    let scripts = [
        "substr(\"a\", 1, 1, 1)",
        "substr(\"abc\")",
        "len(3)",
        "str()",
        "split(\"a\")",
        "join(3)",
        "join(\"a\")",
        "find(\"a\")",
        "replace(\"a\")",
        "fixed(1, 2, 3)",
        "dec()",
        "dec(\"x\")",
        "big()",
        "big(\"x\")",
        "frac(1)",
        "frac(1.5, 2)",
        "frac(\"a\", \"b\")",
        "modpow(2, 3)",
        "modpow(2.5, 3, 5)",
        "mean()",
        "mean(\"x\")",
        "mean({\"a\"})",
        "anova({1})",
        "quartile({1, 2})",
        "quartile({1, 2}, 1.5)",
        "ztest({1, 2})",
        "ztest(\"x\", 0, 1)",
        "zinterval({1, 2})",
        "invnorm()",
        "qslerp(j, k)",
        "qslerp(j, {1}, 0.5)",
        "qrot(j)",
        "qrot(j, 3)",
        "qrot(j, {1, 2})",
        "qrot({1, 2, 3}, {1, 2, 3})",
        "m2q()",
        "m2q(3)",
        "m2q([[1, 2]])",
        "det(\"x\")",
        "quaternion(1, 2, 3)",
        "quaternion(1, \"x\", 2, 3)",
        "npv(0.1)",
        "npv(\"a\", 2)",
        "irr(3)",
        "npv(0.1, {\"x\"})",
        "irr({\"x\"})",
        "solve 1 == 2",
        "solve x + y == 9",
        "solve x^2 == \"a\"",
        "derivative(1)",
        "derivative(x^2, \"a\")",
        "integral(x)",
        "integral({1}, 0, 1)",
        "integral(x, \"a\", 1)",
        "integral(x*y, 0, 1)",
        "if 1 then 2",
        "not 1",
        "1 and 2",
        "1 or \"x\"",
        "while 1 do 2",
        "break",
        "continue",
        "return 1",
        "{1, 2}[5]",
        "[[1, 2]][5]",
        "\"abc\"[9]",
        "{1, 2}[\"a\"]",
        "{1, \"a\"} + 1",
        "{1, 2} + \"x\"",
        "[[1]] + [[1, 2]]",
        "[[1, 2]] * [[1]]",
        "[[1]] ^ [[1]]",
        "[[1]] ^ 1.5",
        "[[1]] ^ 2000",
        "[[1, 2]] ^ 2",
        "[[1, 2]] / [[1, 2]]",
        "[[1]] * \"x\"",
        "[[1]] - \"x\"",
        "\"x\" * [[1]]",
        "2 m * \"x\"",
        "(2 m) ^ (2 m)",
        "\"abc\" * 2",
        "5.5!",
        "1 << 10^100",
        "gcd(2.5, 4)",
        "2.5 & 3",
        "bits(2.5)",
        "bits(1, 2)",
        "totient(2.5)",
        "for i in 3 do 1",
        "for i in 1 to 5 step \"x\" do 1",
        "{a, b} = 3",
        "{a, b} = {1}",
        "linreg({1}, {2, 3})",
        "atan2(1)",
        "sin()",
        "arg()",
        "arg(j)",
        "log2(j)",
        "round(1.5, \"x\")",
        "sort({\"a\"})",
        "now(1)",
        "jd(2026)",
        "jd(2026.5, 1, 1)",
        "jd(2026, 1, 1, \"a\")",
        "december_solstice(2026.5)",
        "phase()",
        "phase(5.5, 1)",
        "qeq2hor(1)",
        "satx(5.5, 1, 1)",
        "satx(1)",
        "qnorm(\"a\")",
        "re({1})",
    ];
    let mut session = Session::new();
    session.set_error_renderer(Some(Box::new(|e| match e.message_key() {
        Some(key) => format!(
            "error: key={key} args={:?}",
            e.message_args()
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
        ),
        None => format!("error: KEYLESS: {e}"),
    })));
    for src in scripts {
        let out = session.submit(src);
        assert!(
            out.starts_with("error: key=err-type-"),
            "{src} rendered without a message key: {out}"
        );
    }
}

/// The graph pipeline raises its Type errors outside the session; the
/// same key rule holds there.
#[test]
fn every_type_error_the_graph_pipeline_raises_carries_a_key() {
    let env = Env::default();
    let sources = [
        "scatter({1}, {1, 2})",
        "scatter({1}, {1}, quadreg)",
        "scatter({}, {})",
        "histogram({})",
        "histogram(3)",
        "histogram({\"a\"})",
        "histogram({1}, \"a\")",
        "boxplot({})",
        "plot x from 1 to \"a\"",
    ];
    for src in sources {
        let e = epher_core::graph::sample_data_plot(src, &env).expect_err("{src} should raise");
        assert_eq!(
            e.message_key().map(|k| k.starts_with("err-type-")),
            Some(true),
            "{src} rendered without a type key: {e}"
        );
    }
}
