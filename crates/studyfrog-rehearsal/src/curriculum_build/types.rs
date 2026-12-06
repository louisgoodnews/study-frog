//! Generated questions, the answer keys kept beside an exam, and the parts that fall short.

use crate::exam_format::ExamItemFormat;

/// One question as generated (by the model or a template), before it is filtered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedQuestion {
    /// Item format.
    pub format: ExamItemFormat,
    /// What is asked (one line).
    pub prompt: String,
    /// The reference answer.
    pub sample_answer: String,
    /// The points the answer must make, one per line.
    pub rubric: Vec<String>,
    /// Points available.
    pub points: u8,
    /// The topic (a chunk's heading).
    pub topic: String,
    /// Answer options for single/multiple select.
    pub options: Vec<String>,
    /// 0-based indices of correct options for single/multiple select.
    pub correct_indices: Vec<usize>,
    /// Optional per-gap hints for fill-in-the-gaps.
    pub gap_hints: Vec<Option<String>>,
    /// Expected answers for fill-in-the-gaps.
    pub gap_answers: Vec<String>,
}

/// The reference answer and scoring of one question, kept beside the exam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerKey {
    /// Item format.
    pub format: ExamItemFormat,
    /// The question it belongs to.
    pub prompt: String,
    /// The reference answer.
    pub sample_answer: String,
    /// The points to look for.
    pub rubric: Vec<String>,
    /// 0-based indices of correct options for single/multiple select.
    pub correct_indices: Vec<usize>,
    /// Expected answers for fill-in-the-gaps.
    pub gap_answers: Vec<String>,
}

/// A part of the exam with fewer questions than the plan asks for (BUG-0055).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatShort {
    /// The format part.
    pub format: ExamItemFormat,
    /// Questions the plan asks for.
    pub wanted: usize,
    /// Questions the exam has.
    pub made: usize,
}
