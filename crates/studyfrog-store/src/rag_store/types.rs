//! The stored embedding of one chunk, and one similarity match.

use studyfrog_core::uid::Uid;

/// A stored chunk embedding for an item.
#[derive(Debug, Clone, PartialEq)]
pub struct ChunkEmbedding {
    /// Unique identifier of the source vault note or document.
    pub item_id: Uid,
    /// 0-based index of the chunk within the source item.
    pub chunk_idx: usize,
    /// Raw text chunk represented by the vector embedding.
    pub text: String,
    /// Dense float32 vector embedding.
    pub vector: Vec<f32>,
}

/// A similarity search match with cosine score.
#[derive(Debug, Clone, PartialEq)]
pub struct SimilarityMatch {
    /// Unique identifier of the matching vault item.
    pub item_id: Uid,
    /// 0-based chunk index within the vault item.
    pub chunk_idx: usize,
    /// Raw text content of the chunk.
    pub text: String,
    /// Cosine similarity score in range [-1.0, 1.0].
    pub similarity: f32,
}
