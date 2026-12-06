//! Building blocks of offline questions: paragraphs, formula prompts and key points.

use crate::curriculum_build::GeneratedQuestion;
use crate::exam_format::ExamItemFormat;

/// Longest key point kept, in characters.
const KEY_POINT_CHARS: usize = 160;

/// The non-empty paragraphs of a text, split on blank lines and trimmed.
pub(super) fn paragraphs(text: &str) -> Vec<String> {
    text.split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect()
}

/// A calculation question for a formula: name the formula and explain its symbols.
pub(super) fn calculation(formula: &str, topic: &str) -> GeneratedQuestion {
    let parts: Vec<&str> = formula
        .split('=')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let name = parts.first().copied().unwrap_or(formula);
    let mut rubric = vec![name.to_owned()];
    if let Some(expression) = parts.get(1) {
        rubric.push((*expression).to_owned());
    }
    GeneratedQuestion {
        format: ExamItemFormat::Calculation,
        prompt: format!("Give the formula for {name} and explain its symbols."),
        sample_answer: formula.to_owned(),
        rubric,
        points: 4,
        topic: topic.to_owned(),
        options: Vec::new(),
        correct_indices: Vec::new(),
        gap_hints: Vec::new(),
        gap_answers: Vec::new(),
    }
}

/// The first sentence or line of a text, cut to `KEY_POINT_CHARS`; the topic when there is none.
pub(super) fn key_point(text: &str, topic: &str) -> String {
    text.split(['.', '\n'])
        .map(str::trim)
        .find(|s| !s.is_empty())
        .map_or_else(
            || topic.to_owned(),
            |s| s.chars().take(KEY_POINT_CHARS).collect(),
        )
}
