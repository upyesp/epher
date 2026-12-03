//! Result composition (ADR-0056, ADR-0100): the rule that decides whether
//! an answer stays on the answer line, and the plot defaults that follow
//! the display a frontend draws on.
//!
//! The rule is a routing question, not a rendering one: the answer line is
//! one calm line under the entry, and everything else gets the result view,
//! where a table, a transcript or a long number has room. A borderline
//! answer moving to the result view is a smaller fault than one the answer
//! line clips (ADR-0035's everything-visible contract).

/// The character a composed result puts between answers (ADR-0056): one
/// answer is one line, and the separator is how a multi-answer transcript
/// is told apart from a single answer that happens to wrap.
pub const ANSWER_SEPARATOR: char = '\u{1f}';

/// True when the answer keeps a result (ADR-0056): exactly one answer, no
/// line breaks, and short enough to read without scrolling. Anything
/// longer - a pasted script's transcript, a table, a long number - renders
/// in the result view instead, one answer per line.
pub fn answer_fits_at(text: &str, narrow: bool) -> bool {
    if text.is_empty() || text.contains(ANSWER_SEPARATOR) || text.contains('\n') {
        return false;
    }
    // Conservative caps keep the answer on one calm line: about 44
    // monospace characters fit the desktop column (46 columns minus its
    // borders), about 24 fit a phone's answer line. One notch over the
    // cap moves to the result view, never clips here.
    let cap = if narrow { 24 } else { 44 };
    text.chars().count() <= cap
}

/// The default 3D line width (the width slider's value, ADR-0055): the
/// desktop range is 0.0-0.4 in 0.05 steps with 0.2 as the default, so the
/// mid-range value is what a fresh plot draws.
pub const THREE_D_DEFAULT_WIDTH: f64 = 0.2;

/// The 3D default on the mobile layout (ADR-0035): the touch contract's
/// original 0.1 - half the desktop default, one screen px at the
/// non-scaling factor. ADR-0055 revised the desktop default without
/// touching this one.
pub const THREE_D_DEFAULT_WIDTH_MOBILE: f64 = 0.1;

/// The 3D width slider's `(max, step)` for the display in question
/// (ADR-0035 amended, ADR-0055): the desktop range is 0.0-0.4 in 0.05
/// steps; the touch layout keeps ADR-0035's original 0.0-0.2 in 0.01
/// steps. Pure so the contract is testable off-wasm.
pub fn three_d_width_range(mobile: bool) -> (f64, f64) {
    if mobile {
        (0.2, 0.01)
    } else {
        (0.4, 0.05)
    }
}

/// The 3D width a fresh plot draws on the display in question (the reset
/// button's target too): ADR-0035's 0.1 on the touch layout, ADR-0055's
/// 0.2 on the desktop.
pub fn three_d_default_width(mobile: bool) -> f64 {
    if mobile {
        THREE_D_DEFAULT_WIDTH_MOBILE
    } else {
        THREE_D_DEFAULT_WIDTH
    }
}
