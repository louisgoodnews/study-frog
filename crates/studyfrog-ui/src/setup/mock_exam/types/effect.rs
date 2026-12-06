use studyfrog_agent::provider::Provider;
use studyfrog_rehearsal::curriculum_build::AnswerKey;
use studyfrog_rehearsal::exam_answer::ExamAnswer;
use studyfrog_rehearsal::exam_format::ExamFormatMix;
use studyfrog_rehearsal::mock_exam::MockExam;

use super::source::ExamSource;

/// Work for the executor.
#[derive(Debug, Clone, PartialEq)]
pub enum MockExamEffect {
    /// Make the exam from a source with the configured item format mix.
    Generate {
        /// Where the text comes from.
        source: ExamSource,
        /// Format mix requested by the student.
        mix: ExamFormatMix,
        /// The exam's title.
        title: String,
        /// The model that writes the questions, if one may see the text.
        provider: Option<Provider>,
    },
    /// List the lecture PDFs of the vault.
    ListSlides,
    /// Grade the answers with the local model (objective items are graded deterministically).
    Grade {
        /// The exam.
        exam: Box<MockExam>,
        /// Its reference answers and rubrics.
        keys: Vec<AnswerKey>,
        /// Structured student answers, one per question.
        answers: Vec<ExamAnswer>,
        /// The local model that judges open-ended answers.
        provider: Provider,
    },
    /// Save the exam as a note in its folder.
    Save {
        /// The folder to save into.
        folder: Option<String>,
        /// The exam's title.
        title: String,
        /// The exam.
        exam: Box<MockExam>,
        /// Its reference answers.
        keys: Vec<AnswerKey>,
    },
}
