use super::*;

/// Builds one first try, for the tests below.
fn t(converted: bool, correct: bool, familiarity: Option<f64>) -> Try {
    Try {
        converted,
        correct,
        familiarity,
    }
}

/// A converted group that is clearly more accurate, with equal familiarity, yields a suggestion with both accuracies.
#[test]
fn a_more_accurate_converted_group_with_similar_familiarity_is_suggested() {
    let tries = [
        t(true, true, Some(0.5)),
        t(true, true, Some(0.5)),
        t(true, true, Some(0.5)),
        t(false, false, Some(0.5)),
        t(false, true, Some(0.5)),
        t(false, false, Some(0.5)),
    ];
    let s = suggest(&tries).expect("a suggestion");
    assert_eq!((s.converted_n, s.original_n), (3, 3));
    assert!((s.converted_accuracy - 1.0).abs() < 1e-9);
    assert!((s.original_accuracy - 1.0 / 3.0).abs() < 1e-9);
}

/// Fewer than the minimum run sample in either group gives no suggestion.
#[test]
fn too_few_tries_in_either_group_give_no_suggestion() {
    let tries = [
        t(true, true, Some(0.1)),
        t(true, true, Some(0.1)),
        t(false, false, Some(0.1)),
        t(false, false, Some(0.1)),
        t(false, false, Some(0.1)),
    ];
    assert_eq!(suggest(&tries), None);
}

/// An accuracy difference under the ten-point gain gives no suggestion.
#[test]
fn an_accuracy_gain_below_ten_points_is_not_enough() {
    let tries = [
        t(true, true, None),
        t(true, true, None),
        t(true, true, None),
        t(false, true, None),
        t(false, true, None),
        t(false, true, None),
    ];
    assert_eq!(suggest(&tries), None);
}

/// When the converted group is more accurate only because it is more familiar, no suggestion is made.
#[test]
fn higher_familiarity_in_the_converted_group_explains_the_accuracy() {
    let tries = [
        t(true, true, Some(0.8)),
        t(true, true, Some(0.8)),
        t(true, true, Some(0.8)),
        t(false, false, Some(0.5)),
        t(false, false, Some(0.5)),
        t(false, true, Some(0.5)),
    ];
    assert_eq!(suggest(&tries), None);
}

/// Without familiarity data on either side, no suggestion is made even if the accuracy gap is large.
#[test]
fn without_familiarity_on_either_side_no_suggestion_is_made() {
    let tries = [
        t(true, true, None),
        t(true, true, None),
        t(true, true, None),
        t(false, false, Some(0.5)),
        t(false, false, Some(0.5)),
        t(false, false, Some(0.5)),
    ];
    assert_eq!(suggest(&tries), None);
}

/// A wrong try counts against the group: it lowers accuracy, so a converted group with a wrong try can still qualify.
#[test]
fn wrong_tries_count_in_the_sample() {
    let tries = [
        t(true, true, Some(0.5)),
        t(true, true, Some(0.5)),
        t(true, false, Some(0.5)),
        t(false, false, Some(0.5)),
        t(false, false, Some(0.5)),
        t(false, false, Some(0.5)),
    ];
    let s = suggest(&tries).expect("a suggestion");
    assert_eq!((s.converted_n, s.original_n), (3, 3));
    assert!((s.converted_accuracy - 2.0 / 3.0).abs() < 1e-9);
}
