//! Scoring one answer end to end: embed the texts with a runtime, then combine.

use super::combine::score_from_embeddings;
use super::types::{Comparison, Score};
use super::verdict::verdict_for;
use crate::runtime::{SlmError, SlmRuntime};
use crate::text::normalize_text;

/// Embed everything with `runtime` and score the answer. An empty answer scores 0 without
/// calling the runtime.
pub fn score_answer<R: SlmRuntime + ?Sized>(
    runtime: &R,
    c: &Comparison<'_>,
) -> Result<Score, SlmError> {
    let answer = normalize_text(c.answer);
    if answer.is_empty() {
        let rubric_hits = vec![false; c.rubric.len()];
        return Ok(Score {
            value: 0.0,
            verdict: verdict_for(0.0, c.min_score),
            rubric_hits,
        });
    }
    let texts: Vec<String> = std::iter::once(answer)
        .chain(std::iter::once(normalize_text(c.reference)))
        .chain(c.accepted.iter().map(|t| normalize_text(t)))
        .chain(c.rubric.iter().map(|t| normalize_text(t)))
        .collect();
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let mut vectors = runtime.embed(&refs)?;
    if vectors.len() != texts.len() {
        return Err(SlmError::Failed(format!(
            "expected {} embeddings, got {}",
            texts.len(),
            vectors.len()
        )));
    }
    let points = vectors.split_off(2 + c.accepted.len());
    let answer_vec = vectors.remove(0);
    Ok(score_from_embeddings(
        &answer_vec,
        &vectors,
        &points,
        (c.min_score, runtime.pivot()),
    ))
}
