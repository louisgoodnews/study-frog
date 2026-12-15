//! The public data of a replay: item histories, the verdict, the calibration bins and the report.

use super::*;

/// One item's history.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplayItem {
    /// Everything that happened to it, ratings included, in any order.
    pub events: Vec<FamEvent>,
    /// What else its value depends on.
    pub ctx: FamContext,
    /// Its ratings with their times.
    pub ratings: Vec<(UnixMs, Rating)>,
}

/// What the replay concludes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Fewer than [`MIN_REVIEWS`] reviews: scored with the defaults, nothing fitted.
    TooFewReviews,
    /// The familiarity-adjusted predictions have the lower log loss on the later part.
    FactorHelps,
    /// Plain FSRS predicts better on the later part: the factor may be switched off.
    PlainBetter,
    /// No clear difference.
    Similar,
}

/// One bin of the calibration table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bin {
    /// Reviews in the bin (by plain prediction).
    pub reviews: u32,
    /// Mean plain prediction.
    pub plain: f32,
    /// Mean adjusted prediction.
    pub adjusted: f32,
    /// Share actually recalled.
    pub recalled: f32,
}

/// The result of a replay.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplayReport {
    /// Reviews scored (every review after an item's first).
    pub scored: usize,
    /// How many histories were replayed: one for every item in every stack that reviewed it.
    pub histories: usize,
    /// The verdict.
    pub verdict: Verdict,
    /// The strength and half-stability used for the adjusted predictions (fitted, or the defaults).
    pub used: FactorParams,
    /// Log loss of plain FSRS and of the adjusted prediction, on the tested part (all of it without a fit).
    pub loss: (f64, f64),
    /// Calibration of the tested part.
    pub bins: Vec<Bin>,
    /// Change in reviews for the same history with the factor, in percent (negative: fewer reviews).
    pub workload_percent: f32,
}
