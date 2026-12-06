//! Points and letters: how the checked rubric points become a score and a band.

use studyfrog_agent::lecture_grade::{label_of, points_of};
use studyfrog_agent::rubric_eval::CriterionResult;

#[test]
fn points_count_only_checked_criteria_and_round_down() {
    let crit = |met: bool, checked: bool| CriterionResult {
        criterion: "c".to_owned(),
        met,
        checked,
        feedback: String::new(),
    };
    assert_eq!(
        points_of(&[crit(true, true), crit(false, true), crit(true, true)]),
        66
    );
    assert_eq!(
        points_of(&[crit(true, true), crit(false, false)]),
        100,
        "unchecked points do not count"
    );
    assert_eq!(
        points_of(&[crit(true, false)]),
        0,
        "nothing checked scores 0"
    );
    assert_eq!(points_of(&[]), 0);
}

#[test]
fn letters_follow_the_score_bands() {
    assert_eq!(label_of(100), "A");
    assert_eq!(label_of(90), "A");
    assert_eq!(label_of(89), "B");
    assert_eq!(label_of(80), "B");
    assert_eq!(label_of(79), "C");
    assert_eq!(label_of(70), "C");
    assert_eq!(label_of(69), "D");
    assert_eq!(label_of(60), "D");
    assert_eq!(label_of(59), "F");
    assert_eq!(label_of(0), "F");
}
