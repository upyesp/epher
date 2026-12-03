//! Result composition (ADR-0056, ADR-0100): the rule that decides whether
//! an answer stays on the answer line, and the line-width defaults a plot
//! takes from the display it is drawn on.

use epher_ui::{
    answer_fits_at, three_d_default_width, three_d_width_range, ANSWER_SEPARATOR,
    THREE_D_DEFAULT_WIDTH, THREE_D_DEFAULT_WIDTH_MOBILE,
};

#[test]
fn a_short_single_answer_stays_on_the_answer_line() {
    // The headless desktop width (>880px): one short answer, no line
    // breaks, fits the answer line (ADR-0056).
    assert!(answer_fits_at("= 2", false));
    assert!(answer_fits_at(
        "= [[1, 2, 3], [4, 5, 6], [7, 8, 10]]",
        false
    ));
    assert!(answer_fits_at("= they agree within 1e-12: true", false));
    // The same entry on a phone: a shorter cap, same decisions otherwise.
    assert!(answer_fits_at("= 0.5", true));
}

#[test]
fn a_transcript_a_table_or_a_long_answer_goes_to_the_result_view() {
    // A composed script result carries one answer per separator.
    assert!(!answer_fits_at("= 2\u{1f}= 6", false));
    assert_eq!(ANSWER_SEPARATOR, '\u{1f}');
    // A table or matrix carries its own line breaks.
    assert!(!answer_fits_at("x  y\n1  2", false));
    // Too long for one calm line, on either display.
    assert!(!answer_fits_at(&format!("= {}", "3".repeat(43)), false));
    assert!(!answer_fits_at(
        "= [[1, 2, 3], [4, 5, 6], [7, 8, 10]]",
        true
    ));
    // Empty keeps whatever routing the absence implies.
    assert!(!answer_fits_at("", false));
}

#[test]
fn the_caps_count_the_whole_line_head_and_all() {
    // The caps are 44 characters on the desktop column and 24 on a
    // phone's answer line; the "= " head counts, as the web counts it.
    assert!(answer_fits_at(&format!("= {}", "3".repeat(42)), false));
    assert!(!answer_fits_at(&format!("= {}", "3".repeat(43)), false));
    assert!(answer_fits_at(&format!("= {}", "3".repeat(22)), true));
    assert!(!answer_fits_at(&format!("= {}", "3".repeat(23)), true));
}

#[test]
fn the_three_d_line_width_slider_follows_the_display() {
    // Touch keeps ADR-0035's original 0.0-0.2 in 0.01 steps and its 0.1
    // default; desktop keeps ADR-0055's 0.0-0.4 in 0.05 steps and 0.2.
    assert_eq!(three_d_width_range(true), (0.2, 0.01));
    assert_eq!(three_d_width_range(false), (0.4, 0.05));
    assert_eq!(three_d_default_width(true), THREE_D_DEFAULT_WIDTH_MOBILE);
    assert_eq!(three_d_default_width(false), THREE_D_DEFAULT_WIDTH);
    assert_eq!(THREE_D_DEFAULT_WIDTH, 0.2);
    assert_eq!(THREE_D_DEFAULT_WIDTH_MOBILE, 0.1);
}
