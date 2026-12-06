//! Dispatch of objective grading by question format.

use crate::curriculum_build::AnswerKey;
use crate::exam_answer::ExamAnswer;
use crate::exam_format::ExamItemFormat;

use super::ObjectiveGrade;
use super::gaps::grade_fill_in_gaps;
use super::select::{grade_multiple_select, grade_single_select};

/// Grade an objective format (`FillInGaps`, `SingleSelect`, `MultipleSelect`), returning `None` for open/calc/case.
pub fn grade_objective(
    format: ExamItemFormat,
    answer: &ExamAnswer,
    key: &AnswerKey,
    options: &[String],
    possible: u32,
) -> Option<ObjectiveGrade> {
    match format {
        ExamItemFormat::SingleSelect => {
            let selected = match answer {
                ExamAnswer::Single(s) => *s,
                _ => None,
            };
            Some(grade_single_select(
                selected,
                &key.correct_indices,
                options,
                possible,
            ))
        }
        ExamItemFormat::MultipleSelect => {
            let empty = Vec::new();
            let flags = match answer {
                ExamAnswer::Multiple(v) => v.as_slice(),
                _ => empty.as_slice(),
            };
            Some(grade_multiple_select(
                flags,
                &key.correct_indices,
                options,
                possible,
            ))
        }
        ExamItemFormat::FillInGaps => {
            let empty = Vec::new();
            let gaps = match answer {
                ExamAnswer::Gaps(v) => v.as_slice(),
                _ => empty.as_slice(),
            };
            Some(grade_fill_in_gaps(gaps, &key.gap_answers, possible))
        }
        ExamItemFormat::OpenQuestion
        | ExamItemFormat::Calculation
        | ExamItemFormat::CaseScenario => None,
    }
}
