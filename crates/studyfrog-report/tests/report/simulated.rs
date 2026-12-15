//! The simulated learner and the backtested forecast.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

#[test]
fn the_simulated_learner_is_repeatable_and_behaves_like_spaced_repetition() {
    let c = SimConfig {
        seed: 7,
        days: 120,
        new_per_day: 10,
        miss_percent: 10,
    };
    let a = simulate_history(&c, &params_default());
    assert_eq!(
        a,
        simulate_history(&c, &params_default()),
        "same seed, same history"
    );
    assert_ne!(
        a,
        simulate_history(&SimConfig { seed: 8, ..c }, &params_default())
    );
    let new = a.iter().filter(|r| r.day == 50).count();
    assert!(
        new > 10,
        "day 50 has the 10 new items plus due reviews: {new}"
    );
    let again = a.iter().filter(|r| r.rating == Rating::Again).count() as f32 / a.len() as f32;
    assert!((0.02..0.3).contains(&again), "lapse share {again}");
    let model = estimate_model(&a, 90);
    assert!((model.new_per_day - 10.0).abs() < 0.5, "{model:?}");
    assert!(model.growth > 1.2 && model.growth <= 5.0, "{model:?}");
}

#[test]
fn the_forecast_is_close_on_a_simulated_history() {
    let params = params_default();
    for seed in [1, 2, 3] {
        let c = SimConfig {
            seed,
            days: 150,
            new_per_day: 12,
            miss_percent: 10,
        };
        let history = simulate_history(&c, &params);
        let e = backtest(&history, 119, 28, &params).unwrap();
        assert!(e.weekly_error < 0.35, "seed {seed}: {e:?}");
        assert!(e.bias.abs() < 0.3, "seed {seed}: {e:?}");
    }
    assert!(
        backtest(&[], 10, 7, &params).is_none(),
        "no history, no backtest"
    );
}
