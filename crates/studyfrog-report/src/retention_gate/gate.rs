//! The gate: split the samples into the two arms and build the report for one mode.

use super::*;

/// Evaluate whether `mode_id` meets Phase 4 delayed-retention and calibration criteria.
pub fn evaluate_delayed_retention_gate(
    mode_id: &str,
    samples: &[DelayedRecallSample],
    min_delay_days: u32,
    min_samples: usize,
) -> DelayedRetentionGateReport {
    let game: Vec<&DelayedRecallSample> = samples
        .iter()
        .filter(|s| {
            s.arm == CohortArm::SeriousGame
                && s.mode_id == mode_id
                && s.delay_days >= min_delay_days
        })
        .collect();
    let ctrl: Vec<&DelayedRecallSample> = samples
        .iter()
        .filter(|s| s.arm == CohortArm::ActiveControl && s.delay_days >= min_delay_days)
        .collect();

    let n_game = game.len();
    let n_control = ctrl.len();
    let game_7d_accuracy = arm_accuracy(&game);
    let control_7d_accuracy = arm_accuracy(&ctrl);
    let cohens_d = cohens_d_binary(game_7d_accuracy, n_game, control_7d_accuracy, n_control);

    let calibration_bias_game = if game.is_empty() {
        0.0
    } else {
        let pred_mean =
            game.iter().map(|s| s.predicted_retrievability).sum::<f64>() / n_game as f64;
        game_7d_accuracy - pred_mean
    };

    let total_ms: u64 = game.iter().map(|s| s.elapsed_ms).sum();
    let due_ms: u64 = game
        .iter()
        .filter(|s| s.is_due_item)
        .map(|s| s.elapsed_ms)
        .sum();
    let time_on_due_ratio = if total_ms == 0 {
        0.0
    } else {
        due_ms as f64 / total_ms as f64
    };

    let (qualifies, verdict_reason) = decide_verdict(
        n_game,
        n_control,
        min_samples,
        cohens_d,
        calibration_bias_game,
        time_on_due_ratio,
    );

    DelayedRetentionGateReport {
        mode_id: mode_id.to_owned(),
        min_delay_days,
        game_7d_accuracy,
        control_7d_accuracy,
        game_21d_accuracy: long_accuracy(&game),
        control_21d_accuracy: long_accuracy(&ctrl),
        cohens_d,
        calibration_bias_game,
        time_on_due_ratio,
        n_game,
        n_control,
        qualifies_for_schedule_update: qualifies,
        verdict_reason,
    }
}
