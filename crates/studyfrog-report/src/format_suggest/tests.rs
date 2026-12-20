use super::*;

/// Builds one recorded try with its conversion outcome, latency and familiarity, for the tests below.
fn t(converted: bool, latency_ms: f64, familiarity: Option<f64>) -> Try {
    Try {
        converted,
        latency_ms,
        familiarity,
    }
}

/// A converted group that is clearly faster, with equal familiarity, yields a suggestion with both medians.
#[test]
fn a_faster_converted_group_with_similar_familiarity_is_suggested() {
    let tries = [
        t(true, 1000.0, Some(0.5)),
        t(true, 1200.0, Some(0.5)),
        t(true, 1100.0, Some(0.5)),
        t(false, 2000.0, Some(0.5)),
        t(false, 2200.0, Some(0.5)),
        t(false, 1800.0, Some(0.5)),
    ];
    let s = suggest(&tries).expect("a suggestion");
    assert_eq!((s.converted_n, s.original_n), (3, 3));
    assert!((s.converted_median_ms - 1100.0).abs() < 1e-9);
    assert!((s.original_median_ms - 2000.0).abs() < 1e-9);
}

/// Fewer than the minimum run sample in either group gives no suggestion.
#[test]
fn too_few_tries_in_either_group_give_no_suggestion() {
    let tries = [
        t(true, 100.0, Some(0.1)),
        t(true, 100.0, Some(0.1)),
        t(false, 900.0, Some(0.1)),
        t(false, 900.0, Some(0.1)),
        t(false, 900.0, Some(0.1)),
    ];
    assert_eq!(suggest(&tries), None);
}

/// A speed difference under the twenty percent margin gives no suggestion.
#[test]
fn a_margin_below_twenty_percent_is_not_enough() {
    let tries = [
        t(true, 900.0, None),
        t(true, 900.0, None),
        t(true, 900.0, None),
        t(false, 1000.0, None),
        t(false, 1000.0, None),
        t(false, 1000.0, None),
    ];
    assert_eq!(suggest(&tries), None);
}

/// When the converted group is faster only because it is more familiar, no suggestion is made.
#[test]
fn higher_familiarity_in_the_converted_group_explains_the_speed() {
    let tries = [
        t(true, 500.0, Some(0.8)),
        t(true, 500.0, Some(0.8)),
        t(true, 500.0, Some(0.8)),
        t(false, 1000.0, Some(0.5)),
        t(false, 1000.0, Some(0.5)),
        t(false, 1000.0, Some(0.5)),
    ];
    assert_eq!(suggest(&tries), None);
}

/// Without familiarity data on either side, no suggestion is made even if the speed gap is large.
#[test]
fn without_familiarity_on_either_side_no_suggestion_is_made() {
    let tries = [
        t(true, 500.0, None),
        t(true, 500.0, None),
        t(true, 500.0, None),
        t(false, 1000.0, Some(0.5)),
        t(false, 1000.0, Some(0.5)),
        t(false, 1000.0, Some(0.5)),
    ];
    assert_eq!(suggest(&tries), None);
}

/// The median of an even-length list is the mean of its two middle values.
#[test]
fn the_median_of_an_even_count_is_the_middle_mean() {
    assert!((median(vec![4.0, 1.0, 3.0, 2.0]) - 2.5).abs() < 1e-9);
}
