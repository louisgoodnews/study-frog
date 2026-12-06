//! Building a mock exam from curriculum chunks (STORY-0186, STORY-0207): format plan, grounding filter,
//! offline templates, and assembly into a [`MockExam`]. Pure.

mod accept;
mod assemble;
mod shortfall;
mod types;

pub use crate::curriculum_templates::{material, templates};
pub use crate::exam_format::{ExamItemFormat, FormatPlan, legacy_plan as plan};
pub use accept::accept;
pub use assemble::assemble;
pub use shortfall::{short_note, shortfalls};
pub use types::{AnswerKey, FormatShort, GeneratedQuestion};
