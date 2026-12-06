//! State of a Memory Mode session and its constructor.

use crate::memory_deck::{MemoryTile, build_tiles};

use super::outcome::MemoryOutcome;

/// One Memory Mode session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemorySession {
    /// The grid, in display order.
    pub tiles: Vec<MemoryTile>,
    /// The first tile of a turn, waiting for its partner.
    pub open: Option<usize>,
    /// The two tiles currently shown as a mismatch.
    pub mismatch: Option<(usize, usize)>,
    /// Elapsed milliseconds at which the mismatch hides again.
    pub mismatch_until_ms: u64,
    /// How long a mismatch stays visible, in milliseconds.
    pub mismatch_delay_ms: u64,
    /// Completed turns (two flips each).
    pub moves: u32,
    /// Matches in a row.
    pub streak: u32,
    /// The longest streak so far.
    pub best_streak: u32,
    /// Elapsed milliseconds.
    pub elapsed_ms: u64,
    /// Time limit for time-attack, or `None` for a plain stopwatch.
    pub limit_ms: Option<u64>,
    /// How the session ended, once it has.
    pub outcome: Option<MemoryOutcome>,
}

/// A new session for the first `pairs` cards, shuffled by `seed`.
pub fn new_memory_session(
    cards: &[(String, String)],
    pairs: usize,
    seed: u64,
    mismatch_delay_ms: u64,
    limit_ms: Option<u64>,
) -> MemorySession {
    MemorySession {
        tiles: build_tiles(cards, pairs, seed),
        open: None,
        mismatch: None,
        mismatch_until_ms: 0,
        mismatch_delay_ms,
        moves: 0,
        streak: 0,
        best_streak: 0,
        elapsed_ms: 0,
        limit_ms,
        outcome: None,
    }
}
