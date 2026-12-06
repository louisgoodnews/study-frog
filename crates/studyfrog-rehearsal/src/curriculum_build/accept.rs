//! Checks that a generated question is one line, well formed and grounded in the notes.

use std::collections::HashSet;

use crate::curriculum::{Chunk, significant_words};
use crate::curriculum_gaps::valid_gap_markers;
use crate::exam_format::ExamItemFormat;

use super::types::GeneratedQuestion;

/// Why a generated question is rejected, or `Ok` when the notes and format rules support it.
pub fn accept(q: &GeneratedQuestion, chunks: &[Chunk]) -> Result<(), String> {
    let prompt = q.prompt.trim();
    if !(10..=400).contains(&prompt.chars().count()) || prompt.contains('\n') {
        return Err("the question must be one line of 10 to 400 characters".to_owned());
    }
    if !(1..=10).contains(&q.points) {
        return Err("points must be between 1 and 10".to_owned());
    }
    if q.sample_answer.trim().is_empty() {
        return Err("a question needs a reference answer".to_owned());
    }
    accept_format(q, prompt)?;
    let Some(chunk) = chunks
        .iter()
        .find(|c| c.topic.eq_ignore_ascii_case(q.topic.trim()))
    else {
        return Err(format!(
            "the topic {:?} is not in the notes (out of syllabus)",
            q.topic
        ));
    };
    let source = significant_words(&chunk.text);
    let answer = significant_words(&q.sample_answer);
    if answer.is_empty() {
        return Err("the reference answer names nothing from the notes".to_owned());
    }
    let grounded = answer.iter().filter(|w| source.contains(w)).count();
    if grounded * 10 < answer.len() * 4 {
        return Err(
            "the reference answer is not supported by the notes (possible hallucination)"
                .to_owned(),
        );
    }
    Ok(())
}

/// Format rules: options and correct indices for selects, and gap answers and blanks for gap questions.
fn accept_format(q: &GeneratedQuestion, prompt: &str) -> Result<(), String> {
    match q.format {
        ExamItemFormat::SingleSelect | ExamItemFormat::MultipleSelect => {
            if q.options.len() < 2 {
                return Err("select questions need at least two options".to_owned());
            }
            let mut seen = HashSet::new();
            for opt in &q.options {
                let norm = opt.trim().to_lowercase();
                if norm.is_empty() || !seen.insert(norm) {
                    return Err("select options must be non-empty and distinct".to_owned());
                }
            }
            let mut idx_seen = HashSet::new();
            if q.correct_indices.is_empty()
                || (q.format == ExamItemFormat::SingleSelect && q.correct_indices.len() != 1)
                || q.correct_indices
                    .iter()
                    .any(|&i| i >= q.options.len() || !idx_seen.insert(i))
            {
                return Err("invalid correct option indices".to_owned());
            }
        }
        ExamItemFormat::FillInGaps => {
            if q.gap_answers.is_empty() || q.gap_answers.len() != q.gap_hints.len() {
                return Err("fill-in-the-gaps requires matching gap answers and hints".to_owned());
            }
            if q.gap_answers.iter().any(|a| a.trim().is_empty()) {
                return Err("gap answers must not be empty".to_owned());
            }
            if prompt.contains("{{c") || !valid_gap_markers(prompt, q.gap_answers.len()) {
                return Err(
                    "fill-in-the-gaps prompt blanks must match gap answers [1]..[n]".to_owned(),
                );
            }
        }
        _ => {}
    }
    Ok(())
}
