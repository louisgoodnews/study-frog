//! Tests of `case_pick_msgs`: the messages a `rehearse choose` sends to the case on screen. Each option
//! gets one message, on only for the chosen numbers (1-based); a number that is not an option is refused.
#![allow(clippy::unwrap_used)]

use super::case_pick_msgs;
use crate::msg::Msg;
use crate::setup::case::CaseMsg;

fn pick(i: usize, on: bool) -> Msg {
    Msg::Case(CaseMsg::RunPick(i, on))
}

#[test]
fn one_message_per_option_with_only_the_chosen_one_on() {
    assert_eq!(
        case_pick_msgs(&[2], 3).unwrap(),
        vec![pick(0, false), pick(1, true), pick(2, false)]
    );
}

#[test]
fn every_chosen_number_is_turned_on() {
    assert_eq!(
        case_pick_msgs(&[1, 3], 3).unwrap(),
        vec![pick(0, true), pick(1, false), pick(2, true)]
    );
}

#[test]
fn choice_zero_is_refused() {
    let err = case_pick_msgs(&[0], 3).unwrap_err();
    assert_eq!(err, "option 0 is not one of the 3");
}

#[test]
fn a_number_above_the_option_count_is_refused() {
    let err = case_pick_msgs(&[4], 3).unwrap_err();
    assert_eq!(err, "option 4 is not one of the 3");
}
