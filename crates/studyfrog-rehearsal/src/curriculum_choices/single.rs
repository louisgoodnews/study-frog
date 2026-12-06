//! Offline single-select questions: one statement per item, with distractors from the other statements.

use crate::curriculum::Chunk;
use crate::curriculum_build::GeneratedQuestion;
use crate::exam_format::ExamItemFormat;

use super::statements::{clip_prompt, collect_statements};

/// Build deterministic offline single-select items from chunk definitions and statements.
pub fn single_select_pool(chunks: &[Chunk]) -> Vec<GeneratedQuestion> {
    let stmts = collect_statements(chunks);
    if stmts.len() < 2 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (idx, target) in stmts.iter().enumerate() {
        let mut distractors: Vec<String> = stmts
            .iter()
            .enumerate()
            .filter(|(j, s)| *j != idx && !s.text.eq_ignore_ascii_case(&target.text))
            .take(3)
            .map(|(_, s)| s.text.clone())
            .collect();
        if distractors.is_empty() {
            continue;
        }
        let total_opts = distractors.len() + 1;
        let correct_pos = (idx * 3 + 1) % total_opts;
        let mut options = Vec::with_capacity(total_opts);
        options.append(&mut distractors);
        options.insert(correct_pos, target.text.clone());
        let prompt = match &target.term {
            Some(term) => clip_prompt(&format!("Which statement accurately describes {term}?")),
            None => clip_prompt(&format!(
                "Which statement is directly supported under {}?",
                target.topic
            )),
        };
        out.push(GeneratedQuestion {
            format: ExamItemFormat::SingleSelect,
            prompt,
            sample_answer: target.text.clone(),
            rubric: vec![target.text.clone()],
            points: 2,
            topic: target.topic.clone(),
            options,
            correct_indices: vec![correct_pos],
            gap_hints: Vec::new(),
            gap_answers: Vec::new(),
        });
    }
    out
}
