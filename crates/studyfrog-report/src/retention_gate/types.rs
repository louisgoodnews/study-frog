//! The gate's data: the two arms, one held-out delayed-recall sample, and the report it yields.

use super::*;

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
