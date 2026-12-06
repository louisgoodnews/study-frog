//! Deterministic objective grading for single-select, multiple-select, and fill-in-the-gaps items (STORY-0207).

mod dispatch;
mod gaps;
mod select;

pub use dispatch::grade_objective;
pub use gaps::{grade_fill_in_gaps, normalize_gap};
pub use select::{grade_multiple_select, grade_single_select};

/// Result of deterministic objective grading for one question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectiveGrade {
    /// Points awarded (`0..=possible`).
    pub earned: u32,
    /// Maximum points for this question.
    pub possible: u32,
    /// Per-gap or per-choice verification items (`(description, ok)`).
    pub checks: Vec<(String, bool)>,
}
