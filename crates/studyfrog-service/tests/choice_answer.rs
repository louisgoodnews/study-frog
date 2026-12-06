#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Grading a choice answer under each scheme: the score, the verdict, the suggested rating and the
//! engine text the run card shows (STORY-0231).

mod choice_answer_common;

use choice_answer_common::*;

use studyfrog_core::choice_grading::ChoiceGrading;
use studyfrog_core::review::Rating;
use studyfrog_service::choice::grade_choice_answer;
use studyfrog_slm::score::Verdict;

#[test]
fn single_choice_correct_is_full_credit_under_every_scheme() {
    let (_dir, session) = vault("single-correct");
    for scheme in [
        ChoiceGrading::AllOrNothing,
        ChoiceGrading::Zapechelnyuk,
        ChoiceGrading::CountPartial,
    ] {
        let out = grade_choice_answer(&session, SINGLE, &[false, true, false], scheme).unwrap();
        assert_eq!(out.scored.score.value, 1.0);
        assert_eq!(out.scored.score.verdict, Verdict::Correct);
        assert_eq!(out.scored.rating, Rating::Good);
    }
}

#[test]
fn single_choice_wrong_or_nothing_is_no_credit() {
    let (_dir, session) = vault("single-wrong");
    for picked in [[true, false, false], [false, false, false]] {
        let out =
            grade_choice_answer(&session, SINGLE, &picked, ChoiceGrading::Zapechelnyuk).unwrap();
        assert_eq!(out.scored.score.value, 0.0);
        assert_eq!(out.scored.score.verdict, Verdict::Incorrect);
        assert_eq!(out.scored.rating, Rating::Again);
    }
}

#[test]
fn multiple_select_partial_credit_suggests_hard() {
    let (_dir, session) = vault("multiple-partial");
    // Whale and Shark chosen: one correct of two, one wrong.
    let picked = [true, true, false];
    let out =
        grade_choice_answer(&session, MULTIPLE, &picked, ChoiceGrading::CountPartial).unwrap();
    assert_eq!(out.scored.score.value, 0.0, "one correct minus one wrong");
    assert_eq!(out.scored.rating, Rating::Again);

    // Whale only: one of two correct, nothing wrong.
    let out = grade_choice_answer(
        &session,
        MULTIPLE,
        &[true, false, false],
        ChoiceGrading::CountPartial,
    )
    .unwrap();
    assert_eq!(out.scored.score.value, 0.5);
    assert_eq!(out.scored.score.verdict, Verdict::Partial);
    assert_eq!(out.scored.rating, Rating::Hard);
    assert_eq!(out.scored.engine, "choice (count-based partial rule)");
}
