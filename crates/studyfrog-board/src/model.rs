//! The board as plain data. Every operation returns a new board.

mod build;
mod describe;
mod query;
mod types;

pub use build::{board_default, card_new};
pub use describe::describe_error;
pub use query::{card_count, find_card, find_column, is_over_limit, over_limit};
pub use types::{Board, BoardError, Card, Column, MoveMode, Place};
