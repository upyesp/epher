//! The error message mechanism (ADR-0098): a core evaluation error
//! carries a stable message key plus typed arguments beside its English
//! Display. Display stays the one true English text for logs, piping,
//! and the CLI; frontends render keyed errors through their Localizer.

use epher_core::{
    eval, graph, parse, parse_latex, parse_script, Env, EpherError, Session,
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
        vec![
            ("ch", "8".to_string()),
            ("marker", "b".to_string())
        ]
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
    assert_eq!(
        e.message_key(),
        Some("err-parse-unexpected-trailing-input")
    );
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
    assert_eq!(
        e.message_key(),
        Some("err-parse-unsupported-latex-command")
    );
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
    assert_eq!(
        e.message_key(),
        Some("err-parse-unbalanced-braces-latex")
    );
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
    assert_eq!(
        e.message_key(),
        Some("err-parse-expected-separator-or-end")
    );
    assert_eq!(
        e.message_args(),
        vec![("other", "Number(2.0)".to_string())]
    );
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
    assert_eq!(
        e.message_key(),
        Some("err-parse-expected-keyword-found")
    );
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
    assert_eq!(
        e.message_args(),
        vec![("other", "Number(1.0)".to_string())]
    );
    assert_eq!(
        e.to_string(),
        "parse error: expected ',' or ')', found Number(1.0)"
    );
}

#[test]
fn a_group_needs_its_closing_paren() {
    let e = parse("(1 2)").unwrap_err();
    assert_eq!(e.message_key(), Some("err-parse-expected-paren-found"));
    assert_eq!(
        e.message_args(),
        vec![("other", "Number(2.0)".to_string())]
    );
    assert_eq!(e.to_string(), "parse error: expected ')', found Number(2.0)");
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
    assert_eq!(
        e.message_key(),
        Some("err-parse-expected-unit-power-inner")
    );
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
        vec![
            ("low", "5.000".to_string()),
            ("high", "1.000".to_string())
        ]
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
    let e =
        graph::sample_data_plot("scatter {1, 2}, {3, 4}, wobble", &Env::default())
            .unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-parse-unknown-scatter-model")
    );
    assert!(e.message_args().is_empty());
    assert_eq!(
        e.to_string(),
        "parse error: the scatter model is one of linreg, quadreg, expreg, powreg, logreg"
    );
}
