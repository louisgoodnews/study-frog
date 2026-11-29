//! Controlled delayed-retention validation gate (`SG-RISK-04`, Phase 4).
//!
//! Evaluates held-out delayed recall (`>= 7` days, plus 21-day slice) between serious-game
//! (`learn_run` / `PracticeOnly`) exposures and active-control (`Flip`/`Answer`) exposures
//! before any game mode may opt into `ScheduleEffect::UpdateSchedule`.
//! Complies with Invariant P1 (zero inherent `impl` blocks).

use studyfrog_core::uid::Uid;

/// Minimum delayed-recall interval (days) for Phase 4 validation (`SG-RISK-04`).
pub const DEFAULT_MIN_DELAY_DAYS: u32 = 7;

/// Long-horizon retention check window (days).
pub const LONG_DELAY_DAYS: u32 = 21;

/// Minimum held-out samples per arm before a mode can qualify.
pub const DEFAULT_MIN_SAMPLES_PER_ARM: usize = 10;

/// Maximum permitted absolute FSRS calibration bias (`|observed - predicted|`).
pub const DEFAULT_MAX_ABS_CALIBRATION_BIAS: f64 = 0.15;

/// Minimum share of game time spent on due items (`SG-RISK-03` / `G3`).
pub const DEFAULT_MIN_DUE_TIME_RATIO: f64 = 0.50;

/// Experimental arm for counterbalanced washout comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CohortArm {
    /// Serious-game or scaffolded `learn_run` exposure.
    SeriousGame,
    /// Standard active-recall baseline (`RunMode::Flip` / `Answer`).
    ActiveControl,
}

/// One held-out delayed-recall observation linked to a prior exposure arm.
#[derive(Debug, Clone, PartialEq)]
pub struct DelayedRecallSample {
    /// Vault item identifier.
    pub item_uid: Uid,
    /// Which arm produced the prior exposure.
    pub arm: CohortArm,
    /// Mode identifier (e.g. `"match"`, `"survival"`, `"encode_gate"`).
    pub mode_id: String,
    /// Days elapsed between exposure and held-out delayed test.
    pub delay_days: u32,
    /// Whether the held-out recall succeeded (`Good`/`Easy` or correct).
    pub recalled: bool,
    /// Time spent on the prior exposure in milliseconds.
    pub elapsed_ms: u64,
    /// FSRS predicted retrievability (`0.0..=1.0`) at the delayed test.
    pub predicted_retrievability: f64,
    /// Whether the item was due at the time of exposure.
    pub is_due_item: bool,
}

/// Quantitative Phase 4 validation verdict (`All et al. 2016` / `Sitzmann 2011` rigor).
#[derive(Debug, Clone, PartialEq)]
pub struct DelayedRetentionGateReport {
    /// Mode evaluated.
    pub mode_id: String,
    /// Minimum delay threshold applied (days).
    pub min_delay_days: u32,
    /// Held-out recall accuracy (`0.0..=1.0`) for `SeriousGame` at `>= min_delay_days`.
    pub game_7d_accuracy: f64,
    /// Held-out recall accuracy (`0.0..=1.0`) for `ActiveControl` at `>= min_delay_days`.
    pub control_7d_accuracy: f64,
    /// Optional 21-day accuracy for `SeriousGame`.
    pub game_21d_accuracy: Option<f64>,
    /// Optional 21-day accuracy for `ActiveControl`.
    pub control_21d_accuracy: Option<f64>,
    /// Standardized effect size (`Cohen's d`) comparing `SeriousGame` vs. `ActiveControl`.
    pub cohens_d: f64,
    /// Calibration bias (`observed - predicted`) in `SeriousGame`.
    pub calibration_bias_game: f64,
    /// Share of `SeriousGame` time spent on due items (`0.0..=1.0`).
    pub time_on_due_ratio: f64,
    /// Held-out sample count in `SeriousGame`.
    pub n_game: usize,
    /// Held-out sample count in `ActiveControl`.
    pub n_control: usize,
    /// Whether the mode passes all Phase 4 criteria for `UpdateSchedule` opt-in.
    pub qualifies_for_schedule_update: bool,
    /// Human-readable rationale for the verdict.
    pub verdict_reason: String,
}

/// Compute pooled Cohen's `d` for two binary recall proportions.
pub fn cohens_d_binary(p_treat: f64, n_treat: usize, p_ctrl: f64, n_ctrl: usize) -> f64 {
    if n_treat < 2 || n_ctrl < 2 {
        return 0.0;
    }
    let var_t = (p_treat * (1.0 - p_treat)).max(1e-6);
    let var_c = (p_ctrl * (1.0 - p_ctrl)).max(1e-6);
    let nt = n_treat as f64;
    let nc = n_ctrl as f64;
    let pooled = (((nt - 1.0) * var_t + (nc - 1.0) * var_c) / (nt + nc - 2.0)).sqrt();
    if pooled <= 1e-9 {
        0.0
    } else {
        (p_treat - p_ctrl) / pooled
    }
}

fn arm_accuracy(samples: &[&DelayedRecallSample]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let ok = samples.iter().filter(|s| s.recalled).count();
    ok as f64 / samples.len() as f64
}

fn long_accuracy(samples: &[&DelayedRecallSample]) -> Option<f64> {
    let long: Vec<&DelayedRecallSample> = samples
        .iter()
        .copied()
        .filter(|s| s.delay_days >= LONG_DELAY_DAYS)
        .collect();
    if long.is_empty() {
        None
    } else {
        Some(arm_accuracy(&long))
    }
}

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

fn decide_verdict(
    n_game: usize,
    n_control: usize,
    min_samples: usize,
    cohens_d: f64,
    bias: f64,
    due_ratio: f64,
) -> (bool, String) {
    if n_game < min_samples || n_control < min_samples {
        return (
            false,
            format!(
                "Insufficient held-out delayed samples (game={n_game}, control={n_control}, required={min_samples}). Remain PracticeOnly."
            ),
        );
    }
    if cohens_d < 0.0 {
        return (
            false,
            format!("Delayed retention effect size d={cohens_d:.3} < 0.0 vs. active control."),
        );
    }
    if bias.abs() > DEFAULT_MAX_ABS_CALIBRATION_BIAS {
        return (
            false,
            format!(
                "FSRS calibration bias {bias:+.3} exceeds +/-{DEFAULT_MAX_ABS_CALIBRATION_BIAS:.2}."
            ),
        );
    }
    if due_ratio < DEFAULT_MIN_DUE_TIME_RATIO {
        return (
            false,
            format!(
                "Time-on-due-cards ratio {due_ratio:.2} is below {DEFAULT_MIN_DUE_TIME_RATIO:.2}."
            ),
        );
    }
    (
        true,
        format!("Passed Phase 4 gate: d={cohens_d:.3}, bias={bias:+.3}, due_ratio={due_ratio:.2}."),
    )
}
