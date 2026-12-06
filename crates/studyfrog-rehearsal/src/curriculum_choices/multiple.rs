//! Offline multiple-select questions: several statements of a topic, with distractors from elsewhere.

use crate::curriculum::Chunk;
use crate::curriculum_build::GeneratedQuestion;
use crate::exam_format::ExamItemFormat;

use super::statements::{Statement, clip_prompt, collect_statements};

/// Build deterministic offline multiple-select items from chunk definitions and statements.
pub fn multiple_select_pool(chunks: &[Chunk]) -> Vec<GeneratedQuestion> {
    let stmts = collect_statements(chunks);
    if stmts.len() < 2 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let multi_topic = chunks
        .iter()
        .filter(|c| stmts.iter().any(|s| s.topic == c.topic))
        .count()
        >= 2;
    if multi_topic {
        for (c_idx, chunk) in chunks.iter().enumerate() {
            let positives: Vec<&Statement> = stmts
                .iter()
                .filter(|s| s.topic == chunk.topic)
                .take(2)
                .collect();
            let distractors: Vec<&Statement> = stmts
                .iter()
                .filter(|s| s.topic != chunk.topic)
                .take(2)
                .collect();
            if positives.is_empty() || distractors.is_empty() {
                continue;
            }
            out.push(build_multi_item(
                &chunk.topic,
                &format!("Select all statements that apply to {}.", chunk.topic),
                &positives,
                &distractors,
                c_idx,
            ));
        }
        if !out.is_empty() {
            return out;
        }
    }
    for (idx, target) in stmts.iter().enumerate() {
        let Some(term) = &target.term else { continue };
        let distractors: Vec<&Statement> = stmts
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != idx)
            .map(|(_, s)| s)
            .take(3)
            .collect();
        if distractors.is_empty() {
            continue;
        }
        out.push(build_multi_item(
            &target.topic,
            &format!("Select all statements that apply to {term}."),
            &[target],
            &distractors,
            idx,
        ));
    }
    out
}

/// One multiple-select item: the positives are the correct options, rotated among the distractors.
fn build_multi_item(
    topic: &str,
    prompt: &str,
    positives: &[&Statement],
    distractors: &[&Statement],
    seed: usize,
) -> GeneratedQuestion {
    let mut tagged: Vec<(bool, String)> = positives
        .iter()
        .map(|s| (true, s.text.clone()))
        .chain(distractors.iter().map(|s| (false, s.text.clone())))
        .collect();
    let len = tagged.len();
    if len > 1 {
        tagged.rotate_left((seed + 1) % len);
    }
    let mut options = Vec::with_capacity(len);
    let mut correct_indices = Vec::new();
    let mut correct_texts = Vec::new();
    for (i, (is_pos, text)) in tagged.into_iter().enumerate() {
        if is_pos {
            correct_indices.push(i);
            correct_texts.push(text.clone());
        }
        options.push(text);
    }
    let sample = correct_texts.join("; ");
    GeneratedQuestion {
        format: ExamItemFormat::MultipleSelect,
        prompt: clip_prompt(prompt),
        sample_answer: sample,
        rubric: correct_texts,
        points: 3,
        topic: topic.to_owned(),
        options,
        correct_indices,
        gap_hints: Vec::new(),
        gap_answers: Vec::new(),
    }
}
