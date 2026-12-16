#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The card and question format-fit report (STORY-0329): tallies, sample size and the sample minimum.

use studyfrog_core::format_compare::MIN_ARM_SAMPLE;
use studyfrog_core::format_fit::FitFormat;
use studyfrog_report::format_fit::{fit_arms, fit_line, fit_lines};

fn outcomes(card_right: usize, card_wrong: usize, question_right: usize) -> Vec<(FitFormat, bool)> {
    let mut v = Vec::new();
    v.extend(std::iter::repeat_n((FitFormat::Card, true), card_right));
    v.extend(std::iter::repeat_n((FitFormat::Card, false), card_wrong));
    v.extend(std::iter::repeat_n(
        (FitFormat::Question, true),
        question_right,
    ));
    v
}

#[test]
fn tallies_count_each_format_with_its_sample_size() {
    let arms = fit_arms(&outcomes(3, 1, 2));
    assert_eq!(arms[0].format, FitFormat::Card);
    assert_eq!((arms[0].n, arms[0].correct), (4, 3));
    assert_eq!((arms[1].n, arms[1].correct), (2, 2));
}

#[test]
fn a_format_never_used_has_no_sample() {
    let arms = fit_arms(&[(FitFormat::Card, true)]);
    assert_eq!(arms[1].n, 0);
    assert_eq!(fit_line(&arms[1]), "Question: no scored first tries yet.");
}

#[test]
fn below_the_minimum_the_line_states_the_count_and_shows_no_accuracy() {
    let arms = fit_arms(&outcomes(5, 0, 0));
    let line = fit_line(&arms[0]);
    assert!(line.contains("5 scored first tries so far"), "{line}");
    assert!(line.contains(&format!("{MIN_ARM_SAMPLE} needed")), "{line}");
    assert!(!line.contains('%'), "{line}");
}

#[test]
fn at_the_minimum_the_line_gives_accuracy_with_the_sample_size() {
    let arms = fit_arms(&outcomes(MIN_ARM_SAMPLE - 5, 5, 0));
    let line = fit_line(&arms[0]);
    assert!(
        line.contains("first-try accuracy 75% over 20 scored first tries"),
        "{line}"
    );
    assert!(line.contains("for your items, so far"), "{line}");
}

#[test]
fn lines_are_keyed_by_persisted_format_name_in_fixed_order() {
    let rows = fit_lines(&[]);
    let keys: Vec<&str> = rows.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["card", "question"]);
}
