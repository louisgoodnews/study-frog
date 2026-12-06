//! Scoring an answer against a reference: pure functions over embeddings (see the scoring spec).

mod answer;
mod calibrate;
mod combine;
mod types;
mod verdict;

pub use answer::score_answer;
pub use calibrate::calibrate;
pub use combine::{POINT_THRESHOLD, SIMILARITY_WEIGHT, score_from_embeddings};
pub use types::{Comparison, Score};
pub use verdict::{PARTIAL_MARGIN, Verdict, verdict_for, verdict_name};
