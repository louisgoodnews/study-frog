//! End-of-run format suggestion (STORY-0329 criterion 7, DEC-0079, DEC-0135).
//!
//! Within one run, the converted items (originally F, shown as C) are compared with the items of the same run that
//! stayed in F. Every first try counts, right or wrong. A suggestion needs enough tries in each group, a first-try
//! accuracy at least [`GAIN`] higher for the converted group, and a familiarity gap no larger than
//! [`FAMILIARITY_GAP`], so that familiarity does not explain the accuracy. Latency is not used (DEC-0135).

/// Fewest first tries per group before a suggestion is possible.
pub const MIN_RUN_SAMPLE: usize = 3;
/// The converted group's first-try accuracy must exceed the original group's by at least this share (0.10 = 10 points).
pub const GAIN: f64 = 0.10;
/// Largest allowed excess of the converted group's mean familiarity over the original group's.
pub const FAMILIARITY_GAP: f64 = 0.10;

/// One first try within a run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Try {
    /// True when the item was converted to the format under test.
    pub converted: bool,
    /// True when the first try was right.
    pub correct: bool,
    /// Familiarity just before the first try, when the item had a review history.
    pub familiarity: Option<f64>,
}

/// The evidence behind a suggestion, shown on the end-of-run summary.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Suggestion {
    /// First-try accuracy in the converted group, from 0 to 1.
    pub converted_accuracy: f64,
    /// First-try accuracy in the original group, from 0 to 1.
    pub original_accuracy: f64,
    /// First tries in the converted group, right or wrong.
    pub converted_n: usize,
    /// First tries in the original group, right or wrong.
    pub original_n: usize,
}

/// Returns the suggestion for one format pair within one run, or `None` when the evidence does not support one.
#[must_use]
pub fn suggest(tries: &[Try]) -> Option<Suggestion> {
    let converted: Vec<Try> = tries.iter().copied().filter(|t| t.converted).collect();
    let original: Vec<Try> = tries.iter().copied().filter(|t| !t.converted).collect();
    if converted.len() < MIN_RUN_SAMPLE || original.len() < MIN_RUN_SAMPLE {
        return None;
    }
    let converted_accuracy = accuracy(&converted);
    let original_accuracy = accuracy(&original);
    if converted_accuracy - original_accuracy < GAIN {
        return None;
    }
    let (c_fam, o_fam) = (mean_familiarity(&converted)?, mean_familiarity(&original)?);
    if c_fam - o_fam > FAMILIARITY_GAP {
        return None;
    }
    Some(Suggestion {
        converted_accuracy,
        original_accuracy,
        converted_n: converted.len(),
        original_n: original.len(),
    })
}

/// The share of tries that were right; `0.0` for an empty list (callers check the sample first).
fn accuracy(tries: &[Try]) -> f64 {
    let right = tries.iter().filter(|t| t.correct).count();
    right as f64 / tries.len().max(1) as f64
}

/// The mean familiarity of the tries that have one; `None` when no try has one.
fn mean_familiarity(tries: &[Try]) -> Option<f64> {
    let known: Vec<f64> = tries.iter().filter_map(|t| t.familiarity).collect();
    if known.is_empty() {
        return None;
    }
    Some(known.iter().sum::<f64>() / known.len() as f64)
}

#[cfg(test)]
mod tests;
