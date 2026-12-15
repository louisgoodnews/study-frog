//! Thresholds of the Phase 4 gate: delay, sample size, calibration bias and due-time share.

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
