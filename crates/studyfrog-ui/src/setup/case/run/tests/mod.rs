#![allow(clippy::unwrap_used)]
use studyfrog_rehearsal::case_study::CaseStudyItem;

use super::{picked_options, score_case};

fn case() -> CaseStudyItem {
    CaseStudyItem {
        vignette: "A clinic needs a screen for anxiety in its intake.".to_owned(),
        decision_prompt: "Which instrument should the clinic use?".to_owned(),
        options: vec![
            "Short screen".to_owned(),
            "Full interview".to_owned(),
            "Self-report scale".to_owned(),
        ],
        expected_choices: vec!["Short screen".to_owned()],
        rubric_criteria: vec!["addresses the time available".to_owned()],
    }
}

#[test]
fn case_picked_options_follow_the_order_of_the_options() {
    let picks = [false, true, true];
    assert_eq!(
        picked_options(&case(), &picks),
        vec!["Full interview".to_owned(), "Self-report scale".to_owned()]
    );
}

#[test]
fn case_picked_options_is_empty_when_nothing_is_ticked() {
    assert!(picked_options(&case(), &[false, false, false]).is_empty());
}

#[test]
fn case_score_marks_the_expected_choice_as_valid() {
    let (_, report) = score_case(&case(), &[true, false, false], "time available");
    assert!(report.choice_valid);
}

#[test]
fn case_score_marks_a_wrong_choice_as_invalid() {
    let (_, report) = score_case(&case(), &[false, true, false], "time available");
    assert!(!report.choice_valid);
}

#[test]
fn case_score_without_a_choice_is_invalid_and_rated_again() {
    let (scored, report) = score_case(&case(), &[false, false, false], "");
    assert!(!report.choice_valid);
    assert_eq!(scored.rating, studyfrog_core::review::Rating::Again);
}

mod exam_choice;
