#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0222: `rehearse choose` and `rehearse submit` over the control protocol. The sample vault's
//! cards are not choice items, so the protocol must refuse a pick and leave the typed-answer path alone.

mod common;
mod control_common;

use control_common::*;

#[test]
fn choose_and_submit_are_refused_on_a_card_that_is_not_a_choice_item() {
    let (vault, logs) = (sample_vault("ctl-choice"), temp_dir("ctl-choice-logs"));
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let input = "rehearse setup --preset all --mode answer\nrehearse start\n\
                 rehearse choose 1\nrehearse choose 9,2\nrehearse submit\nstate\n";
    let r = session(&mut e, &logs.path, input);
    assert_eq!(r.len(), 6, "{r:#?}");
    assert_eq!(r[0]["ok"], true, "{r:#?}");
    assert_eq!(r[1]["ok"], true, "{r:#?}");
    for i in [2, 3] {
        assert!(
            r[i]["error"]
                .as_str()
                .unwrap()
                .contains("not a choice item"),
            "{r:#?}"
        );
    }
    // With no choice on screen, a submit is the ordinary typed-answer submit, which the card accepts.
    assert_eq!(r[4]["ok"], true, "{r:#?}");
}
