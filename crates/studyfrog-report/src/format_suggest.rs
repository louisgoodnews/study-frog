//! End-of-run format suggestion (STORY-0329 criterion 7, DEC-0079).
//!
//! Within one run, the converted items (originally F, shown as C) are compared with the items of
//! the same run that stayed in F. A suggestion needs enough correct first tries in each group, a
//! median at least [`MARGIN`] lower for the converted group, and a familiarity gap no larger than
//! [`FAMILIARITY_GAP`], so that familiarity does not explain the speed.

/// Fewest correct first tries per group before a suggestion is possible.
pub const MIN_RUN_SAMPLE: usize = 3;
/// The converted median must be at most this share of the original median.
pub const MARGIN: f64 = 0.8;
/// Largest allowed excess of the converted group's mean familiarity over the original group's.
pub const FAMILIARITY_GAP: f64 = 0.10;

/// One correct first try within a run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Try {
    /// True when the item was converted to the format under test.
    pub converted: bool,
    /// Time to the first answer, in milliseconds.
    pub latency_ms: f64,
    /// Familiarity just before the first try, when the item had a review history.
    pub familiarity: Option<f64>,
}

/// The evidence behind a suggestion, shown on the end-of-run summary.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Suggestion {
    pub converted_median_ms: f64,
    pub original_median_ms: f64,
    pub converted_n: usize,
    pub original_n: usize,
}

/// Returns the suggestion for one format pair within one run, or `None` when the evidence does not
/// support one.
#[must_use]
pub fn suggest(tries: &[Try]) -> Option<Suggestion> {
    let converted: Vec<Try> = tries.iter().copied().filter(|t| t.converted).collect();
    let original: Vec<Try> = tries.iter().copied().filter(|t| !t.converted).collect();
    if converted.len() < MIN_RUN_SAMPLE || original.len() < MIN_RUN_SAMPLE {
        return None;
    }
    let converted_median_ms = median(converted.iter().map(|t| t.latency_ms).collect());
    let original_median_ms = median(original.iter().map(|t| t.latency_ms).collect());
    if converted_median_ms > MARGIN * original_median_ms {
        return None;
    }
    let (c_fam, o_fam) = (mean_familiarity(&converted)?, mean_familiarity(&original)?);
    if c_fam - o_fam > FAMILIARITY_GAP {
        return None;
    }
    Some(Suggestion {
        converted_median_ms,
        original_median_ms,
        converted_n: converted.len(),
        original_n: original.len(),
    })
}

/// The mean familiarity of the tries that have one; `None` when no try has one.
fn mean_familiarity(tries: &[Try]) -> Option<f64> {
    let known: Vec<f64> = tries.iter().filter_map(|t| t.familiarity).collect();
    if known.is_empty() {
        return None;
    }
    Some(known.iter().sum::<f64>() / known.len() as f64)
}

/// The median of a non-empty list; the mean of the two middle values for an even count.
fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    if values.len() % 2 == 0 {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(converted: bool, latency_ms: f64, familiarity: Option<f64>) -> Try {
        Try {
            converted,
            latency_ms,
            familiarity,
        }
    }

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

    #[test]
    fn the_median_of_an_even_count_is_the_middle_mean() {
        assert!((median(vec![4.0, 1.0, 3.0, 2.0]) - 2.5).abs() < 1e-9);
    }
}
