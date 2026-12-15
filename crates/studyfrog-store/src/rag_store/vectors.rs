//! Encoding vectors, cosine similarity and ranking chunks by it.

use super::types::ChunkEmbedding;
use super::types::SimilarityMatch;
use crate::error::StoreError;

/// Serialize a slice of f32 floats into a little-endian byte vector.
pub fn encode_vector_blob(vector: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(vector.len() * 4);
    for &val in vector {
        bytes.extend_from_slice(&val.to_le_bytes());
    }
    bytes
}

/// Deserialize a little-endian byte vector into a vector of f32 floats.
pub fn decode_vector_blob(blob: &[u8]) -> Result<Vec<f32>, StoreError> {
    let (chunks, remainder) = blob.as_chunks::<4>();
    if !remainder.is_empty() {
        return Err(StoreError::Corrupt(format!(
            "invalid vector blob length: {} is not a multiple of 4",
            blob.len()
        )));
    }
    let mut out = Vec::with_capacity(chunks.len());
    for chunk in chunks {
        out.push(f32::from_le_bytes(*chunk));
    }
    Ok(out)
}

/// Compute cosine similarity between two float vectors.
///
/// Returns a score in `[-1.0, 1.0]`, or `0.0` if lengths differ or norms are zero.
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let mut dot = 0.0f32;
    let mut norm_a = 0.0f32;
    let mut norm_b = 0.0f32;
    for (x, y) in a.iter().zip(b.iter()) {
        dot += x * y;
        norm_a += x * x;
        norm_b += y * y;
    }
    let denom = norm_a.sqrt() * norm_b.sqrt();
    if denom <= f32::EPSILON || !denom.is_finite() {
        return 0.0;
    }
    (dot / denom).clamp(-1.0, 1.0)
}

/// Rank chunk embeddings by descending cosine similarity against a query vector,
/// returning at most `top_k` matches.
pub fn rank_chunks_by_similarity(
    query_vector: &[f32],
    chunks: &[ChunkEmbedding],
    top_k: usize,
) -> Vec<SimilarityMatch> {
    if top_k == 0 || chunks.is_empty() {
        return Vec::new();
    }
    let mut matches: Vec<SimilarityMatch> = chunks
        .iter()
        .map(|c| SimilarityMatch {
            item_id: c.item_id,
            chunk_idx: c.chunk_idx,
            text: c.text.clone(),
            similarity: cosine_similarity(query_vector, &c.vector),
        })
        .collect();

    matches.sort_by(|a, b| b.similarity.total_cmp(&a.similarity));
    matches.truncate(top_k);
    matches
}
