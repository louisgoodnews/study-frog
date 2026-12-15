//! SQLite storage for vault text embeddings and cosine similarity search.
//!
//! Complies with Invariant P1 (pure free functions) and P6 (<= 250 LOC).

mod store;
mod types;
mod vectors;

pub use store::delete_item_embeddings;
pub use store::ensure_rag_schema;
pub use store::insert_chunk_embedding;
pub use store::load_chunk_embeddings;
pub use types::ChunkEmbedding;
pub use types::SimilarityMatch;
pub use vectors::cosine_similarity;
pub use vectors::decode_vector_blob;
pub use vectors::encode_vector_blob;
pub use vectors::rank_chunks_by_similarity;
