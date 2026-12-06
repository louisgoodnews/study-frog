#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Multiple-select grading under the all-or-nothing and Zapechelnyuk schemes, and the engine text (STORY-0231).

mod choice_answer_common;

use choice_answer_common::*;

use studyfrog_core::choice_grading::ChoiceGrading;
use studyfrog_core::review::Rating;
use studyfrog_service::choice::{CHOICE_ENGINE, choice_rule_text, grade_choice_answer};
use studyfrog_slm::score::Verdict;

#[test]
fn multiple_select_all_or_nothing_is_exact() {
    let (_dir, session) = vault("multiple-aon");
    let full = grade_choice_answer(
        &session,
        MULTIPLE,
        &[true, false, true],
        ChoiceGrading::AllOrNothing,
    )
    .unwrap();
    assert_eq!(full.scored.score.value, 1.0);
    assert_eq!(full.scored.rating, Rating::Good);

    let missing = grade_choice_answer(
        &session,
        MULTIPLE,
        &[true, false, false],
        ChoiceGrading::AllOrNothing,
    )
    .unwrap();
    assert_eq!(missing.scored.score.value, 0.0);
    assert_eq!(missing.scored.rating, Rating::Again);
}

#[test]
fn zapechelnyuk_credits_one_over_the_number_chosen() {
    let (_dir, session) = vault("zapechelnyuk");
    // Whale and Bat and Shark chosen: k = 3, two correct among them: 1/3.
    let out = grade_choice_answer(
        &session,
        MULTIPLE,
        &[true, true, true],
        ChoiceGrading::Zapechelnyuk,
    )
    .unwrap();
    assert!((out.scored.score.value - 1.0 / 3.0).abs() < 1e-6);
    assert_eq!(out.scored.score.verdict, Verdict::Partial);
    assert_eq!(out.scored.rating, Rating::Hard);
    assert_eq!(out.scored.engine, "choice (Zapechelnyuk rule)");
    assert!(!out.grade.correct);
}

#[test]
fn zapechelnyuk_every_correct_option_chosen_earns_one_over_k() {
    let (_dir, session) = vault("zapechelnyuk-full");
    // Whale and Bat chosen, both correct: k = 2, so half credit, a Partial verdict and Hard.
    let out = grade_choice_answer(
        &session,
        MULTIPLE,
        &[true, false, true],
        ChoiceGrading::Zapechelnyuk,
    )
    .unwrap();
    assert_eq!(out.scored.score.value, 0.5);
    assert_eq!(out.scored.score.verdict, Verdict::Partial);
    assert_eq!(out.scored.rating, Rating::Hard);
}

#[test]
fn engine_text_names_the_rule_for_choice_scores_only() {
    assert_eq!(CHOICE_ENGINE, "choice");
    assert_eq!(
        choice_rule_text("choice (Zapechelnyuk rule)"),
        Some("Zapechelnyuk rule")
    );
    assert_eq!(choice_rule_text("words"), None);
    assert_eq!(choice_rule_text("choice"), None);
}
