#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Phase 4 controlled delayed-retention validation tests (`SG-RISK-04`).

use studyfrog_core::uid::Uid;
use studyfrog_report::retention_gate::{
    CohortArm, DEFAULT_MIN_DELAY_DAYS, DelayedRecallSample, evaluate_delayed_retention_gate,
};

fn sample(
    id: u128,
    arm: CohortArm,
    delay_days: u32,
    recalled: bool,
    is_due_item: bool,
) -> DelayedRecallSample {
    DelayedRecallSample {
        item_uid: Uid(id),
        arm,
        mode_id: "survival".into(),
        delay_days,
        recalled,
        elapsed_ms: 4_000,
        predicted_retrievability: 0.80,
        is_due_item,
    }
}

#[test]
fn gate_passes_when_delayed_recall_and_calibration_meet_criteria() {
    let mut samples = Vec::new();
    for i in 1..=12 {
        samples.push(sample(i, CohortArm::SeriousGame, 10, i <= 10, true));
        samples.push(sample(100 + i, CohortArm::ActiveControl, 10, i <= 9, true));
    }
    let report = evaluate_delayed_retention_gate("survival", &samples, DEFAULT_MIN_DELAY_DAYS, 10);
    assert!(report.qualifies_for_schedule_update);
    assert!(report.cohens_d >= 0.0);
    assert!(report.time_on_due_ratio >= 0.50);
}

#[test]
fn gate_rejects_insufficient_samples_negative_d_or_due_farming() {
    let mut samples = Vec::new();
    for i in 1..=10 {
        samples.push(sample(i, CohortArm::SeriousGame, 10, i <= 4, true));
        samples.push(sample(100 + i, CohortArm::ActiveControl, 10, i <= 9, true));
    }
    let negative =
        evaluate_delayed_retention_gate("survival", &samples, DEFAULT_MIN_DELAY_DAYS, 10);
    assert!(!negative.qualifies_for_schedule_update);
    assert!(negative.cohens_d < 0.0);

    let short = evaluate_delayed_retention_gate("survival", &samples[..4], 7, 10);
    assert!(!short.qualifies_for_schedule_update);
}
