//! The judgement on a score: its verdict type, persisted name, and the cut-offs that choose it.

/// The overall judgement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// At or above the item's minimum score.
    Correct,
    /// Within 0.2 below the minimum score.
    Partial,
    /// Anything lower.
    Incorrect,
}

/// Persisted name of a verdict.
pub fn verdict_name(v: Verdict) -> &'static str {
    match v {
        Verdict::Correct => "correct",
        Verdict::Partial => "partial",
        Verdict::Incorrect => "incorrect",
    }
}

/// How far below the minimum score still counts as partly right.
pub const PARTIAL_MARGIN: f32 = 0.2;

/// The verdict for a score and a minimum.
pub fn verdict_for(value: f32, min_score: f32) -> Verdict {
    if value >= min_score {
        Verdict::Correct
    } else if value >= min_score - PARTIAL_MARGIN {
        Verdict::Partial
    } else {
        Verdict::Incorrect
    }
}
