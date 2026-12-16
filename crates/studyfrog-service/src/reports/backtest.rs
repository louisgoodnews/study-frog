//! Backtests the forecast on the real history, or on a simulated one when the real one is too short.

use studyfrog_report::backtest::{DatedReview, backtest};
use studyfrog_report::simulate::{SimConfig, simulate_history};
use studyfrog_srs::params::Params;

use super::types::{BACKTEST_DAYS, BacktestReport, MIN_REAL_HISTORY_DAYS};

/// Scores the forecast on the real history when it is long enough, else on a simulated history.
pub(super) fn backtest_report(
    history: &[DatedReview],
    today: i64,
    params: &Params,
) -> BacktestReport {
    let first = history.first().map(|r| r.day);
    if first.is_some_and(|f| today - f >= MIN_REAL_HISTORY_DAYS) {
        let error = backtest(history, today - BACKTEST_DAYS as i64, BACKTEST_DAYS, params);
        if error.is_some() {
            return BacktestReport {
                error,
                simulated: false,
            };
        }
    }
    let sim = simulate_history(
        &SimConfig {
            seed: 1,
            days: 150,
            new_per_day: 12,
            miss_percent: 10,
        },
        params,
    );
    BacktestReport {
        error: backtest(&sim, 119, BACKTEST_DAYS, params),
        simulated: true,
    }
}
