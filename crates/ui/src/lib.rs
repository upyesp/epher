//! The epher UI model (ADR-0100).
//!
//! One crate holds the presentation logic every frontend shares, so a
//! keypad, hint, result-composition or theme change lands once and every
//! frontend paints it (ADR-0100). The migration is a strangler: a frontend
//! reads a slice here when that slice is touched, and never restates it.

pub mod composition;
pub mod keypad;
pub mod theme;

pub use composition::{
    answer_fits_at, three_d_default_width, three_d_width_range, ANSWER_SEPARATOR,
    THREE_D_DEFAULT_WIDTH, THREE_D_DEFAULT_WIDTH_MOBILE,
};

pub use theme::{contrast_ratio, Rgb, SystemAppearance, Theme, ThemeColors, DARK, LIGHT, NIGHT};

pub use keypad::{
    keypad_banks, keypad_hint_key, Insert, KeyKind, KeypadBank, KeypadKey, KEYPAD_COLUMNS,
    KEYPAD_VISIBLE_ROWS, SUFFIX_MARKER,
};
