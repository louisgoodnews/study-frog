//! Descriptive statistics over a side's run medians: median, run-to-run spread and the repeat rule.

use super::{REPEAT_SPREAD, TEN_RUNS};

/// Median of the values; NaN for an empty slice.
pub fn median(xs: &[f64]) -> f64 {
    let mut v = xs.to_vec();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    match n {
        0 => f64::NAN,
        _ if n % 2 == 1 => v[n / 2],
        _ => (v[n / 2 - 1] + v[n / 2]) / 2.0,
    }
}

/// Run-to-run spread: (max - min) / mean. The same definition as `scripts/bench-spread.sh`.
pub fn spread(xs: &[f64]) -> f64 {
    let mean = xs.iter().sum::<f64>() / xs.len() as f64;
    let (lo, hi) = xs
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &x| {
            (lo.min(x), hi.max(x))
        });
    (hi - lo) / mean
}

/// True when a side with fewer than `TEN_RUNS` runs has spread above `REPEAT_SPREAD`.
pub fn needs_ten_runs(samples: &[f64]) -> bool {
    samples.len() < TEN_RUNS && spread(samples) > REPEAT_SPREAD
}
