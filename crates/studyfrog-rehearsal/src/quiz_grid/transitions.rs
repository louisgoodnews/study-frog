//! State transitions of a Quiz Grid round: pick, reveal, answer and completion.

use super::types::{CellStatus, QuizCell, QuizGridSession};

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
