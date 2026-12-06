//! The regression decision: which way a comparison is called.

/// The three outcomes of a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Regression,
    Improvement,
    NoChange,
}

/// The decision, given the ratio, its interval and the effect-size floor.
pub fn verdict_of(ratio: f64, ci_low: f64, ci_high: f64, floor: f64) -> Verdict {
    if ci_low > 1.0 && ratio - 1.0 > floor {
        Verdict::Regression
    } else if ci_high < 1.0 && 1.0 - ratio > floor {
        Verdict::Improvement
    } else {
        Verdict::NoChange
    }
}
