//! Fixture pairs and the test-friendly constructor of the Match Mode state.
//!
//! Complies with Invariant P1: free functions only.

use studyfrog_rehearsal::match_mode::match_session_new;

use super::{MatchUiState, empty_match_ui};
use studyfrog_service::match_pairs::MatchFilter;

/// Default biological/science terms reserved for unit tests and fixtures.
pub fn default_match_pairs() -> Vec<(String, String)> {
    [
        ("Mitochondria", "Cellular energy production (ATP)"),
        ("Ribosome", "Protein translation and synthesis"),
        (
            "Endoplasmic Reticulum",
            "Lipid synthesis and protein folding",
        ),
        ("Chloroplast", "Photosynthetic glucose generation"),
        ("Golgi Apparatus", "Macromolecule sorting and secretion"),
        ("Lysosome", "Enzymatic waste degradation"),
    ]
    .into_iter()
    .map(|(a, b)| (a.into(), b.into()))
    .collect()
}

/// Creates a new `MatchUiState` from explicit `pairs` (falls back to test fixtures when empty).
pub fn new_match_ui(pairs: Vec<(String, String)>, now_ms: u32, seed: u64) -> MatchUiState {
    let effective = if pairs.is_empty() {
        default_match_pairs()
    } else {
        pairs
    };
    let mut ms = empty_match_ui(None, MatchFilter::All, false);
    ms.pair_count = effective.len().clamp(2, 8);
    ms.session = match_session_new(&effective, now_ms, seed);
    ms.pool = effective.clone();
    ms.pairs_source = effective;
    ms.round_seq = 1;
    ms
}
