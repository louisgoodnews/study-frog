//! Category Quiz Grid (Jeopardy-style tiered board) state machine (`EPIC-079`).
//!
//! Organizes due/weak vault items by stack/category and difficulty tier (100 / 200 / 300),
//! preserving `Uid`s and producing a mastery-first debrief with 1-click drill for misses.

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

/// Create a new Quiz Grid session from cells.
pub fn new_quiz_grid(cells: Vec<QuizCell>) -> QuizGridSession {
    QuizGridSession {
        cells,
        active_cell: None,
        revealed: false,
        points: 0,
    }
}

/// Select an open cell by index to answer.
pub fn pick_cell(s: &QuizGridSession, idx: usize) -> QuizGridSession {
    let Some(cell) = s.cells.get(idx) else {
        return s.clone();
    };
    if cell.status != CellStatus::Open {
        return s.clone();
    }
    let mut next = s.clone();
    next.active_cell = Some(idx);
    next.revealed = false;
    next
}

/// Reveal the reference answer for the active cell.
pub fn reveal_cell(s: &QuizGridSession) -> QuizGridSession {
    if s.active_cell.is_none() {
        return s.clone();
    }
    let mut next = s.clone();
    next.revealed = true;
    next
}

/// Submit whether the learner answered the active cell correctly.
pub fn answer_cell(s: &QuizGridSession, correct: bool) -> QuizGridSession {
    let Some(idx) = s.active_cell else {
        return s.clone();
    };
    let mut next = s.clone();
    if let Some(cell) = next.cells.get_mut(idx) {
        if correct {
            cell.status = CellStatus::Won;
            next.points += i32::from(cell.tier);
        } else {
            cell.status = CellStatus::Missed;
        }
    }
    next.active_cell = None;
    next.revealed = false;
    next
}

/// Return true when every cell on the board has been answered.
pub fn is_grid_complete(s: &QuizGridSession) -> bool {
    s.cells.iter().all(|c| c.status != CellStatus::Open)
}

/// Build the debrief summary for the Quiz Grid round.
pub fn quiz_grid_debrief(s: &QuizGridSession) -> QuizGridDebrief {
    let won = s
        .cells
        .iter()
        .filter(|c| c.status == CellStatus::Won)
        .count();
    let missed_uids: Vec<Uid> = s
        .cells
        .iter()
        .filter(|c| c.status == CellStatus::Missed)
        .map(|c| c.uid)
        .collect();
    let missed = missed_uids.len();
    let answered = won + missed;
    let accuracy_pct = (won * 100).checked_div(answered).unwrap_or(100) as u8;
    let due_or_weak_count = s.cells.iter().filter(|c| c.is_due_or_weak).count();
    QuizGridDebrief {
        total: s.cells.len(),
        won,
        missed,
        accuracy_pct,
        points: s.points,
        due_or_weak_count,
        missed_uids,
    }
}
