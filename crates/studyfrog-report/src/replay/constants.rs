//! Named constants of the replay: the day length, the fit's search grid and the calibration bins.

/// Milliseconds in a day.
pub(super) const DAY_MS: i64 = 86_400_000;
/// Reviews needed before values are fitted and a verdict is given.
pub const MIN_REVIEWS: usize = 1000;
/// Share of the history (the earlier part) the fit uses.
pub(super) const TRAIN_SHARE: f64 = 0.8;
/// A difference in log loss smaller than this is no difference.
pub(super) const MARGIN: f64 = 0.002;
/// Factor strengths the fit tries.
pub(super) const STRENGTHS: [f32; 7] = [0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0];
/// Half-stabilities, in days, the fit tries.
pub(super) const HALVES: [f32; 5] = [10.0, 20.0, 30.0, 60.0, 120.0];
/// Number of calibration bins over the predicted recall.
pub(super) const BINS: usize = 10;
