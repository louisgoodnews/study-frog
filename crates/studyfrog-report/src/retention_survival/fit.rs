//! Fitting the memory scale to the measured curves, and the half-life that follows from it.

use super::*;

/// Root mean squared gap between measured and predicted recall, weighted by reviews, over the bins with reviews.
pub(super) fn rmse(bins: &[CurveBin]) -> Option<f32> {
    let (mut sq, mut n) = (0.0_f32, 0_u32);
    for b in bins.iter().filter(|b| b.count.reviews > 0) {
        let d = rate_of(&b.count)? - predicted_of(&b.count)?;
        sq += d * d * b.count.reviews as f32;
        n += b.count.reviews;
    }
    (n > 0).then(|| (sq / n as f32).sqrt())
}

/// Predicted recall at relative time `ratio = t / S` for memory that lasts `scale` times longer.
fn curve(ratio: f32, scale: f32, p: &Params) -> f32 {
    (1.0 + p.factor * ratio / scale).powf(p.decay)
}

/// The memory scale that best fits the measured recall of every bin (grid search, weighted by reviews).
pub fn fit_memory_scale(tiers: &[TierCurve], p: &Params) -> Option<f32> {
    let bins: Vec<(f32, f32, f32)> = tiers
        .iter()
        .flat_map(|t| t.bins.iter())
        .filter_map(|b| {
            let n = b.count.reviews as f32;
            Some((b.count.ratio_sum / n.max(1.0), rate_of(&b.count)?, n))
        })
        .collect();
    let total: f32 = bins.iter().map(|b| b.2).sum();
    if total < MIN_FIT_REVIEWS as f32 {
        return None;
    }
    let error = |scale: f32| -> f32 {
        bins.iter()
            .map(|(ratio, rate, n)| n * (curve(*ratio, scale, p) - rate).powi(2))
            .sum()
    };
    (0..=120)
        .map(|i| 0.25 * 1.0236_f32.powi(i))
        .min_by(|a, b| error(*a).total_cmp(&error(*b)))
}

/// Days until recall falls to one half for an item of stability `s`.
pub fn half_life_days(s: f32, p: &Params) -> f32 {
    s / p.factor * (0.5_f32.powf(1.0 / p.decay) - 1.0)
}
