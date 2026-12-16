//! Deterministic sampling of one Match mode round from the pool of pairs.

use super::types::MatchFilter;

/// Advances the xorshift random state and returns the next value; a zero state starts from a fixed seed.
pub(crate) fn next_xorshift64(state: &mut u64) -> u64 {
    let mut x = if *state == 0 {
        0x853c_49e6_748f_ea9b
    } else {
        *state
    };
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

/// Deterministically sample up to `count` pairs from `pool` using `seed`.
pub fn sample_match_round(
    pool: &[(String, String)],
    count: usize,
    seed: u64,
    filter: MatchFilter,
) -> Vec<(String, String)> {
    if pool.is_empty() || count == 0 {
        return Vec::new();
    }
    let window = match filter {
        MatchFilter::All => pool.len(),
        MatchFilter::DueFirst | MatchFilter::LeastFamiliar => {
            count.saturating_mul(2).min(pool.len())
        }
    };
    let mut indices: Vec<usize> = (0..window).collect();
    let mut rng = seed;
    for i in (1..indices.len()).rev() {
        let j = (next_xorshift64(&mut rng) as usize) % (i + 1);
        indices.swap(i, j);
    }
    indices
        .into_iter()
        .take(count.min(pool.len()))
        .map(|i| pool[i].clone())
        .collect()
}
