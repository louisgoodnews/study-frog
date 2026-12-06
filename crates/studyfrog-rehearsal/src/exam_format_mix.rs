//! Format mix validation and proportional count resolution for mock exams (STORY-0207).

mod plan;
mod types;
mod validate;

pub use plan::{
    default_format_mix, legacy_plan, plan_count, plan_total, resolved_mix_total, set_plan_count,
};
pub use types::{
    DEFAULT_EXAM_QUESTIONS, ExamFormatMix, FormatAllocation, FormatPlan, MAX_EXAM_QUESTIONS,
    MixMode,
};
pub use validate::{resolve_format_plan, validate_format_mix};
