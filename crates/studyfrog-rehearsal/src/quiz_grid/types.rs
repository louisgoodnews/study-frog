//! Data types of the Quiz Grid board, cells and debrief.

use studyfrog_core::uid::Uid;

/// Status of a single cell on the Quiz Grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellStatus {
    /// Available to pick.
    Open,
    /// Answered correctly.
    Won,
    /// Answered incorrectly.
    Missed,
}

/// One cell in the Quiz Grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizCell {
    /// Vault item identifier.
    pub uid: Uid,
    /// Category / stack title.
    pub category: String,
    /// Point tier (`100`, `200`, or `300`) mapped to difficulty/familiarity.
    pub tier: u16,
    /// Prompt or front text.
    pub prompt: String,
    /// Reference answer or back text.
    pub answer: String,
    /// Whether this item is due or weak.
    pub is_due_or_weak: bool,
    /// Current cell status.
    pub status: CellStatus,
}

/// Pure state of a Quiz Grid round.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizGridSession {
    /// All cells on the board.
    pub cells: Vec<QuizCell>,
    /// Index of the currently open cell being answered, if any.
    pub active_cell: Option<usize>,
    /// Whether the active cell's answer is revealed.
    pub revealed: bool,
    /// Mastery-weighted points earned.
    pub points: i32,
}

/// Debrief summary after finishing or closing a Quiz Grid round.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizGridDebrief {
    /// Total cells on the board.
    pub total: usize,
    /// Cells answered correctly.
    pub won: usize,
    /// Cells missed.
    pub missed: usize,
    /// Accuracy percentage (`0..=100`) over answered cells.
    pub accuracy_pct: u8,
    /// Total points earned.
    pub points: i32,
    /// Share of cells that were due or weak.
    pub due_or_weak_count: usize,
    /// Missed item UIDs for 1-click drill.
    pub missed_uids: Vec<Uid>,
}
