//! Assembly of an exam from generated questions: sections, time limit and the answer keys.

use crate::exam_format::{section_heading, section_order};
use crate::mock_exam::{ExamQuestion, ExamSection, MockExam, QuestionPoints};

use super::types::{AnswerKey, GeneratedQuestion};

/// Put the questions into the exam's sections (`Part A`..`Part F`) and keep their reference answers beside it.
pub fn assemble(title: &str, questions: &[GeneratedQuestion]) -> (MockExam, Vec<AnswerKey>) {
    let mut sections = Vec::new();
    let mut keys = Vec::new();
    for format in section_order() {
        let qs: Vec<&GeneratedQuestion> = questions.iter().filter(|q| q.format == format).collect();
        if qs.is_empty() {
            continue;
        }
        sections.push(ExamSection {
            name: section_heading(format).to_owned(),
            questions: qs
                .iter()
                .map(|q| ExamQuestion {
                    format: q.format,
                    prompt: q.prompt.trim().to_owned(),
                    topic: q.topic.clone(),
                    points: QuestionPoints(q.points),
                    options: q.options.clone(),
                    gap_hints: q.gap_hints.clone(),
                })
                .collect(),
        });
        keys.extend(qs.iter().map(|q| AnswerKey {
            format: q.format,
            prompt: q.prompt.trim().to_owned(),
            sample_answer: q.sample_answer.clone(),
            rubric: q.rubric.clone(),
            correct_indices: q.correct_indices.clone(),
            gap_answers: q.gap_answers.clone(),
        }));
    }
    let points: u32 = questions.iter().map(|q| u32::from(q.points)).sum();
    let time = (points * 3).clamp(
        crate::mock_exam::MIN_TIME_LIMIT_MIN,
        crate::mock_exam::MAX_TIME_LIMIT_MIN,
    );
    (
        MockExam {
            title: title.to_owned(),
            time_limit_min: time,
            sections,
        },
        keys,
    )
}
