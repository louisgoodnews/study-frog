use super::*;

#[test]
pub(super) fn rmse_on_empty_samples_is_zero() {
    assert_eq!(calculate_rmse(&DEFAULT_WEIGHTS, &[]), 0.0);
}

#[test]
pub(super) fn rmse_calculation_on_synthetic_samples() {
    let samples = vec![
        review_record(10.0, 3.0, 10.0, true),
        review_record(10.0, 3.0, 10.0, false),
    ];
    let rmse = calculate_rmse(&DEFAULT_WEIGHTS, &samples);
    // Predict retrievability at t=10, S=10 is 0.9.
    // Errors are (0.9 - 1.0) = -0.1, and (0.9 - 0.0) = 0.9.
    // Squared errors: 0.01 + 0.81 = 0.82.
    // Mean: 0.41. Sqrt(0.41) ≈ 0.6403.
    assert!((rmse - 0.41_f32.sqrt()).abs() < 1e-4);
}

#[test]
pub(super) fn optimization_on_empty_samples_returns_none() {
    assert!(run_fsrs_optimization(&[], None).is_none());
}

#[test]
pub(super) fn optimization_reduces_loss_and_computes_metrics() {
    let mut samples = Vec::new();
    for i in 1..=80 {
        let elapsed = (i as f32) * 0.25;
        let stability = 5.0;
        let recalled = i % 3 != 0;
        samples.push(review_record(stability, 4.0, elapsed, recalled));
    }

    let mut cfg = default_adam_config();
    cfg.max_epochs = 30;

    let metrics = run_fsrs_optimization(&samples, Some(&cfg))
        .expect("optimization should produce metrics for non-empty samples");

    assert_eq!(metrics.sample_count, samples.len());
    assert!(metrics.initial_loss > 0.0);
    assert!(metrics.final_loss > 0.0);
    assert!(metrics.final_loss <= metrics.initial_loss);
    assert!(metrics.loss_reduction_pct >= 0.0);
    assert!(metrics.rmse > 0.0);
    assert_eq!(metrics.optimized_weights.len(), 21);
}

#[test]
pub(super) fn reviews_to_records_converts_history_after_initial_learning() {
    let params = params_default();
    let item = Uid(11);

    // Initial review: establishes state, no prior record to evaluate.
    let r1 = Review {
        item,
        rating: Rating::Good,
        at: UnixMs(1_000_000),
        elapsed_days: 0.0,
    };
    assert!(reviews_to_records(&[r1], &params).is_empty());

    // Subsequent review: has prior stability and elapsed days.
    let r2 = Review {
        item,
        rating: Rating::Easy,
        at: UnixMs(1_086_400_000),
        elapsed_days: 1.0,
    };
    let records = reviews_to_records(&[r1, r2], &params);
    assert_eq!(records.len(), 1);
    assert!(records[0].stability > 0.0);
    assert!(records[0].difficulty > 0.0);
    assert_eq!(records[0].elapsed_days, 1.0);
    assert!(records[0].recalled);

    // Third review with Again rating (recalled = false).
    let r3 = Review {
        item,
        rating: Rating::Again,
        at: UnixMs(1_172_800_000),
        elapsed_days: 2.0,
    };
    let records3 = reviews_to_records(&[r1, r2, r3], &params);
    assert_eq!(records3.len(), 2);
    assert!(!records3[1].recalled);
    assert_eq!(records3[1].elapsed_days, 2.0);
}
