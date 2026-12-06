#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Board rules: WIP limits, drag/push/pull, editing, and invariants over random operations.

mod columns;
mod limits;
mod moves;

use studyfrog_board::edit::add_card;
use studyfrog_board::model::{Board, MoveMode, board_default, card_new};
use studyfrog_core::uid::Uid;

const BACKLOG: Uid = Uid(1);
const DOING: Uid = Uid(2);
const REVIEW: Uid = Uid(3);
const DONE: Uid = Uid(4);

fn board() -> Board {
    board_default([BACKLOG, DOING, REVIEW, DONE])
}

fn with_cards(n: u128) -> Board {
    (0..n).fold(board(), |b, i| {
        add_card(
            &b,
            BACKLOG,
            card_new(Uid(100 + i), &format!("t{i}")),
            MoveMode::Strict,
        )
        .unwrap()
    })
}

fn titles(b: &Board, col: usize) -> Vec<&str> {
    b.columns[col]
        .cards
        .iter()
        .map(|c| c.title.as_str())
        .collect()
}
