use studyfrog_service::exam_gen::Generated;

use super::super::format_modal::FormatModalMsg;
use super::super::grading;
use super::source::SlideChoice;

/// Messages of the mock exam.
#[derive(Debug, Clone, PartialEq)]
pub enum MockExamMsg {
    /// Validate stack and open the format selection modal.
    Open,
    /// List the lecture PDFs of the vault, to make an exam from one of them.
    OpenSlides,
    /// The lecture PDFs listed (or why they could not be).
    Slides(Result<Vec<SlideChoice>, String>),
    /// Open the format selection modal for a chosen lecture PDF.
    FromSlide(String),
    /// Action inside the format selection modal.
    FormatModal(FormatModalMsg),
    /// The exam was made (or why it was not).
    Generated(Result<Box<Generated>, String>),
    /// Save the exam as a note.
    Save,
    /// The note was saved (its path) or not (why).
    Saved(Result<String, String>),
    /// Show or hide the reference answers.
    ToggleAnswers,
    /// Start writing the answers.
    Start,
    /// Update a free-text answer.
    AnswerText(usize, String),
    /// Update one gap in a fill-in-the-gaps answer.
    AnswerGap(usize, usize, String),
    /// Choose an option in a single-select answer.
    AnswerSingle(usize, usize),
    /// Toggle an option in a multiple-select answer.
    AnswerMultiple(usize, usize, bool),
    /// Grade the answers written so far.
    Finish,
    /// Set the pass mark of the exam, in whole percent (STORY-0187).
    SetPassMark(f32),
    /// The answers were graded by the local model.
    Graded(Vec<grading::Graded>),
    /// Close the exam view.
    Close,
}
