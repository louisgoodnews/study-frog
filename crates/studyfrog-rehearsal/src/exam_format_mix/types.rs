//! Types of an exam item format mix: the mix mode, the per-format allocations and the resolved plan.

use super::plan::default_format_mix;
use crate::exam_format::ExamItemFormat;

/// Maximum number of questions in one generated mock exam.
pub const MAX_EXAM_QUESTIONS: usize = 50;

/// Default total question count for a generated mock exam.
pub const DEFAULT_EXAM_QUESTIONS: usize = 10;

/// How the user specifies the item format mix in the modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MixMode {
    /// Proportional weights scaled to `total_questions`.
    #[default]
    Weights,
    /// Exact question counts per enabled format.
    Counts,
}

/// Per-format enable toggle and count or weight value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatAllocation {
    /// The item format this row configures.
    pub format: ExamItemFormat,
    /// Whether this format is included in the generated exam.
    pub enabled: bool,
    /// Exact count (in [`MixMode::Counts`]) or relative weight (in [`MixMode::Weights`]).
    pub value: usize,
}

/// User-configured item format mix for mock exam generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamFormatMix {
    /// Whether `value` means exact counts or proportional weights.
    pub mode: MixMode,
    /// Target total questions when `mode == MixMode::Weights`.
    pub total_questions: usize,
    /// Per-format allocations in `ALL_EXAM_FORMATS` order.
    pub formats: [FormatAllocation; 6],
}

impl Default for ExamFormatMix {
    fn default() -> Self {
        default_format_mix()
    }
}

/// Resolved exact question counts per format, indexed by `format_index`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FormatPlan {
    /// Counts in `ALL_EXAM_FORMATS` order.
    pub counts: [usize; 6],
}
