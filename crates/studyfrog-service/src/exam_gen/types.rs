//! The types of exam generation: the model as a function, and the generated exam with its report.

use studyfrog_rehearsal::curriculum_build::{AnswerKey, FormatShort};
use studyfrog_rehearsal::mock_exam::MockExam;

/// The model as the generator asks it: system instructions and user message in; reply out.
pub type Ask<'a> = dyn FnMut(&str, &str) -> Result<String, String> + 'a;

/// The result: the exam, its reference answers, and what the stages did with each question.
#[derive(Debug, Clone, PartialEq)]
pub struct Generated {
    /// The exam, ready to run.
    pub exam: MockExam,
    /// The reference answer and scoring of each question, in the exam's order.
    pub keys: Vec<AnswerKey>,
    /// Questions the model wrote that the notes support.
    pub from_model: usize,
    /// Questions made from templates (no model, a failed chunk, or too few from the model).
    pub from_templates: usize,
    /// Why questions were rejected or a chunk failed, one line each.
    pub rejected: Vec<String>,
    /// The parts that have fewer questions than the plan asks for, because the notes lack material (BUG-0055).
    pub short: Vec<FormatShort>,
}
