//! Seeded bootstrap interval for the ratio of two sides' medians, so the same input gives the same interval.

use super::stats::median;

/// Bootstrap resamples per interval.
const RESAMPLES: usize = 2000;
/// Seed for the xorshift generator, so the interval is reproducible.
const SEED: u64 = 0x5EED_F00D;

/// Bootstrap 95% interval of median(new) / median(base), each side resampled with replacement.
/// Seeded, so the same input always gives the same interval.
pub fn bootstrap_ci(base: &[f64], new: &[f64]) -> (f64, f64) {
    let mut state = SEED;
    let mut ratios: Vec<f64> = (0..RESAMPLES)
        .map(|_| {
            let b = resample(base, &mut state);
            let n = resample(new, &mut state);
            median(&n) / median(&b)
        })
        .collect();
    ratios.sort_by(f64::total_cmp);
    (percentile(&ratios, 0.025), percentile(&ratios, 0.975))
}

/// One bootstrap sample: `xs.len()` values drawn from `xs` with replacement.
fn resample(xs: &[f64], state: &mut u64) -> Vec<f64> {
    (0..xs.len())
        .map(|_| xs[next_index(state, xs.len())])
        .collect()
}

/// xorshift64* step, returning an index below `len`. `state` must not be zero.
fn next_index(state: &mut u64, len: usize) -> usize {
    *state ^= *state >> 12;
    *state ^= *state << 25;
    *state ^= *state >> 27;
    let r = state.wrapping_mul(0x2545_F491_4F6C_DD1D);
    (r % len as u64) as usize
}

/// The value at quantile `p` of an already sorted, non-empty slice (nearest rank).
fn percentile(sorted: &[f64], p: f64) -> f64 {
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[idx]
}
