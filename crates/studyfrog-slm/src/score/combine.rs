//! Combining embeddings into a score: best reference match, weighted with the rubric coverage.

use super::calibrate::calibrate;
use super::types::Score;
use super::verdict::verdict_for;
use crate::vector::cosine;

/// Cosine at which a rubric point counts as covered.
pub const POINT_THRESHOLD: f32 = 0.5;
/// Weight of the reference similarity when a rubric is present.
pub const SIMILARITY_WEIGHT: f32 = 0.6;

/// Combine embeddings into a score. `candidates` are the reference and the accepted answers,
/// `points` the rubric; each slice holds vectors already computed for those texts.
pub fn score_from_embeddings(
    answer: &[f32],
    candidates: &[Vec<f32>],
    points: &[Vec<f32>],
    (min_score, pivot): (f32, f32),
) -> Score {
    let similarity = |other: &Vec<f32>| calibrate(cosine(answer, other), pivot);
    let best = candidates
        .iter()
        .map(similarity)
        .fold(0.0_f32, f32::max)
        .clamp(0.0, 1.0);
    let rubric_hits: Vec<bool> = points
        .iter()
        .map(|p| similarity(p) >= POINT_THRESHOLD)
        .collect();
    let value = if rubric_hits.is_empty() {
        best
    } else {
        let ratio = rubric_hits.iter().filter(|h| **h).count() as f32 / rubric_hits.len() as f32;
        SIMILARITY_WEIGHT * best + (1.0 - SIMILARITY_WEIGHT) * ratio
    };
    let value = value.clamp(0.0, 1.0);
    Score {
        value,
        verdict: verdict_for(value, min_score),
        rubric_hits,
    }
}
