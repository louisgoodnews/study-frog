#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Match mode round sampling: a seeded round has the requested size and varies with the seed (TASK-0300).

use studyfrog_service::match_pairs::{MatchFilter, sample_match_round};

#[test]
fn sample_match_round_varies_with_seed_and_respects_count() {
    let pool: Vec<(String, String)> = (0..12)
        .map(|i| (format!("Prompt {i}"), format!("Answer {i}")))
        .collect();
    let r1 = sample_match_round(&pool, 6, 11, MatchFilter::All);
    let r2 = sample_match_round(&pool, 6, 99, MatchFilter::All);
    assert_eq!(r1.len(), 6);
    assert_eq!(r2.len(), 6);
    assert_ne!(r1, r2, "different seeds should deal different rounds");
}
