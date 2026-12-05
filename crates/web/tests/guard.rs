//! The destructive-key guard's decision table (issue #316, the
//! ADR-0094 amendment): the first activation of a destructive gesture
//! arms, the same gesture again performs, and while one action is
//! armed the other gesture is just another interaction: it cancels
//! without performing. The browser wiring around this table stays
//! thin; the table is what the acceptance criteria pin.

use epher_web::{guard_outcome, DestructiveGesture, GuardOutcome};

use DestructiveGesture::{ClearHistory, Reset};

#[test]
fn the_first_activation_arms() {
    assert_eq!(guard_outcome(None, ClearHistory), GuardOutcome::Arm);
    assert_eq!(guard_outcome(None, Reset), GuardOutcome::Arm);
}

#[test]
fn the_same_gesture_again_performs() {
    assert_eq!(
        guard_outcome(Some(ClearHistory), ClearHistory),
        GuardOutcome::Perform
    );
    assert_eq!(guard_outcome(Some(Reset), Reset), GuardOutcome::Perform);
}

#[test]
fn the_other_gesture_cancels_without_performing() {
    assert_eq!(
        guard_outcome(Some(ClearHistory), Reset),
        GuardOutcome::Disarm
    );
    assert_eq!(
        guard_outcome(Some(Reset), ClearHistory),
        GuardOutcome::Disarm
    );
}
