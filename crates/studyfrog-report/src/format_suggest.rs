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
    /// Median time to a correct first try in the converted group, in milliseconds.
    pub converted_median_ms: f64,
    /// Median time to a correct first try in the original group, in milliseconds.
    pub original_median_ms: f64,
    /// Correct first tries in the converted group.
    pub converted_n: usize,
    /// Correct first tries in the original group.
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
    if values.len().is_multiple_of(2) {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    }
}

#[cfg(test)]
mod tests;
