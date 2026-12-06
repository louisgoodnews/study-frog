//! Category quiz grid (Jeopardy-style tiered board) state machine (`EPIC-079`).
//!
//! Organizes due/weak vault items by stack/category and difficulty tier (100 / 200 / 300),
//! preserving `Uid`s and producing a mastery-first debrief with 1-click drill for misses.

mod debrief;
mod transitions;
mod types;

pub use debrief::quiz_grid_debrief;
pub use transitions::{answer_cell, is_grid_complete, new_quiz_grid, pick_cell, reveal_cell};
pub use types::{CellStatus, QuizCell, QuizGridDebrief, QuizGridSession};
