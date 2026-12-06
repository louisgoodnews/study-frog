//! Debrief summary of a finished or closed Quiz Grid round.

use studyfrog_core::uid::Uid;

use super::types::{CellStatus, QuizGridDebrief, QuizGridSession};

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
