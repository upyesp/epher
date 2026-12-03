//! The epher UI model (ADR-0100).
//!
//! One crate holds the presentation logic every frontend shares, so a
//! keypad, hint, result-composition or theme change lands once and every
//! frontend paints it (ADR-0100). The migration is a strangler: a frontend
//! reads a slice here when that slice is touched, and never restates it.

pub mod keypad;

pub use keypad::{
    keypad_banks, keypad_hint_key, Insert, KeyKind, KeypadBank, KeypadKey, KEYPAD_COLUMNS,
    KEYPAD_VISIBLE_ROWS, SUFFIX_MARKER,
};
