//! Extract real prompt/answer pairs from vault flashcards and questions for Match mode (EPIC-075).
//!
//! Complies with Invariant P1: zero inherent impl blocks; all logic lives in pure free functions.

mod load;
mod sample;
mod scope;
mod types;

pub use crate::match_text::strip_markdown;

pub use load::load_match_pairs;
pub(crate) use load::{DAY_MS, doc_pair};
pub(crate) use sample::next_xorshift64;
pub use sample::sample_match_round;
pub(crate) use scope::{cmp_items, in_scope};
pub use types::{MatchFilter, MatchPairPool, MatchPairRequest};
