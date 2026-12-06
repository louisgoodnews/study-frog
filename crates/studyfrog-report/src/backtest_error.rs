//! How far a backtest forecast was from what happened: the error measures and their comparison.

/// How far a forecast was from what happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BacktestError {
    /// Days compared.
    pub days: usize,
    /// Mean absolute difference per day, in reviews.
    pub mae_per_day: f32,
    /// Mean absolute error of the weekly totals, as a share of the actual totals.
    pub weekly_error: f32,
    /// Predicted total minus actual total, as a share of the actual total (positive: over-forecast).
    pub bias: f32,
}

/// Compare a forecast with the real counts.
pub fn compare(predicted: &[f32], actual: &[u32]) -> BacktestError {
    let days = predicted.len().min(actual.len());
    let abs: f32 = (0..days)
        .map(|i| (predicted[i] - actual[i] as f32).abs())
        .sum();
    let weeks: Vec<(f32, f32)> = (0..days)
        .step_by(7)
        .map(|s| {
            let e = (s + 7).min(days);
            (
                predicted[s..e].iter().sum(),
                actual[s..e].iter().sum::<u32>() as f32,
            )
        })
        .collect();
    let weekly_abs: f32 = weeks.iter().map(|(p, a)| (p - a).abs()).sum();
    let (total_p, total_a): (f32, f32) = weeks
        .iter()
        .fold((0.0, 0.0), |(p, a), w| (p + w.0, a + w.1));
    let share = |x: f32| if total_a > 0.0 { x / total_a } else { 0.0 };
    BacktestError {
        days,
        mae_per_day: if days > 0 { abs / days as f32 } else { 0.0 },
        weekly_error: share(weekly_abs),
        bias: share(total_p - total_a),
    }
}
