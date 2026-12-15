//! Thresholds and edges of the survival analysis: maturity, the stability tiers, the ratio bins and the fitting minimum.

/// Stability (days) from which an item counts as mature.
pub const MATURE_DAYS: f32 = 21.0;
/// Edges of the stability tiers in days.
pub const TIER_EDGES: [f32; 4] = [0.0, 7.0, 30.0, 90.0];
/// Edges of the `t / S` bins of a forgetting curve.
pub const RATIO_EDGES: [f32; 5] = [0.0, 0.5, 1.0, 2.0, 4.0];
/// Reviews needed before the memory scale and half-life are fitted.
pub const MIN_FIT_REVIEWS: u32 = 30;
