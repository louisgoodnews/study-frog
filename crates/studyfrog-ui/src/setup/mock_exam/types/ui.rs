use studyfrog_rehearsal::exam_answer::ExamAnswer;
use studyfrog_rehearsal::exam_format::ExamFormatMix;
use studyfrog_service::exam_gen::Generated;

use super::super::grading;
use super::source::SlideChoice;

/// The exam view: the exam made, and whether its answers are shown.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MockExamUi {
    /// The folder the notes came from.
    pub folder: Option<String>,
    /// The exam's title.
    pub title: String,
    /// The exam is being written, or the PDFs are being listed.
    pub loading: bool,
    /// The answers are being graded by the local model.
    pub judging: bool,
    /// Format mix used for this exam.
    pub format_mix: ExamFormatMix,
    /// The exam, once made.
    pub result: Option<Box<Generated>>,
    /// Why there is no exam.
    pub error: Option<String>,
    /// What the student should know about how the exam was made.
    pub note: Option<String>,
    /// The lecture PDFs to choose from.
    pub slides: Option<Vec<SlideChoice>>,
    /// The reference answers are shown.
    pub show_answers: bool,
    /// The vault path of the saved note.
    pub saved: Option<String>,
    /// The student is writing the answers.
    pub started: bool,
    /// Structured answers, one per question.
    pub answers: Vec<ExamAnswer>,
    /// The graded questions, once the exam is finished.
    pub graded: Option<Vec<grading::Graded>>,
    /// When the exam was started, on the app clock in seconds.
    pub started_at: Option<f64>,
    /// Whole seconds of the exam's time used.
    pub elapsed_sec: u32,
    /// The answers are locked: submitted, and the result not yet shown.
    pub locked: bool,
    /// The pass mark in percent, when set; `None` is the default.
    pub pass_mark: Option<f32>,
}
