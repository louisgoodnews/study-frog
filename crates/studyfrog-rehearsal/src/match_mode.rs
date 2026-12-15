//! Match Mode state machine, tile pairing mechanics, and monotonic timer.
//!
//! Complies with Invariant P1: zero inherent impl blocks; domain logic is
//! implemented entirely in pure free functions.

mod score;
mod select;
mod setup;
mod timer;

pub use score::compute_match_score;
pub use select::select_tile;
pub use setup::match_session_new;
pub use timer::{format_match_time, update_match_timer};

/// The role/kind of a match tile: either prompt (question/term) or answer (definition).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileKind {
    /// Front of the card (prompt/term).
    Prompt,
    /// Back of the card (answer/definition).
    Answer,
}

/// The visual and interactive status of a tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum TileStatus {
    Idle,
    Selected,
    Matched,
    Mismatch { until_ms: u32 },
}

/// A single interactive tile within the match grid.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct MatchTile {
    pub id: usize,
    pub pair_id: usize,
    pub text: String,
    pub kind: TileKind,
    pub status: TileStatus,
}

/// Full state of an active match mode session drill.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct MatchModeSession {
    pub tiles: Vec<MatchTile>,
    pub selected_first: Option<usize>,
    pub pairs_remaining: usize,
    pub start_t_ms: u32,
    pub elapsed_ms: u32,
    pub penalty_ms: u32,
    pub streak: u32,
    pub best_streak: u32,
    pub mismatches: u32,
    pub completed: bool,
}

/// Result of a user tile selection attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum MatchOutcome {
    Selected(usize),
    Deselected,
    Matched {
        pair_id: usize,
        streak: u32,
    },
    Mismatch {
        penalty_ms: u32,
    },
    Completed {
        total_time_ms: u32,
        best_streak: u32,
    },
    Ignored,
}
