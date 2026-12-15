//! Building a fresh Match Mode session: tile layout and the seeded shuffle.

use super::{MatchModeSession, MatchTile, TileKind, TileStatus};

/// Advance the xorshift64 generator in `state` and return the next value.
fn next_xorshift64(state: &mut u64) -> u64 {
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

/// Append one idle tile for `pair_id` with the given text and kind.
fn push_tile(v: &mut Vec<MatchTile>, pair_id: usize, text: String, kind: TileKind) {
    v.push(MatchTile {
        id: 0,
        pair_id,
        text,
        kind,
        status: TileStatus::Idle,
    });
}

/// Creates a new match mode session from pairs of `(prompt, answer)`.
pub fn match_session_new(
    pairs: &[(String, String)],
    start_t_ms: u32,
    seed: u64,
) -> MatchModeSession {
    let take_count = pairs.len().min(8);
    let mut tiles = Vec::with_capacity(take_count * 2);
    for (pair_id, (prompt, answer)) in pairs.iter().take(take_count).enumerate() {
        push_tile(&mut tiles, pair_id, prompt.clone(), TileKind::Prompt);
        push_tile(&mut tiles, pair_id, answer.clone(), TileKind::Answer);
    }
    let mut rng = seed;
    let n = tiles.len();
    if n > 1 {
        for i in (1..n).rev() {
            let r = (next_xorshift64(&mut rng) as usize) % (i + 1);
            tiles.swap(i, r);
        }
    }
    for (idx, tile) in tiles.iter_mut().enumerate() {
        tile.id = idx;
    }
    MatchModeSession {
        tiles,
        selected_first: None,
        pairs_remaining: take_count,
        start_t_ms,
        elapsed_ms: 0,
        penalty_ms: 0,
        streak: 0,
        best_streak: 0,
        mismatches: 0,
        completed: take_count == 0,
    }
}
