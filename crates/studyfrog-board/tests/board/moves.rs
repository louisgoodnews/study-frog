//! Walking cards across the board, and refusals for unknown ids.

use super::{BACKLOG, DOING, with_cards};
use studyfrog_board::edit::{add_card, remove_card};
use studyfrog_board::model::{BoardError, MoveMode, card_new, find_card};
use studyfrog_board::moves::{move_card, pull, push};
use studyfrog_core::uid::Uid;

#[test]
fn push_and_pull_walk_a_card_across_the_board() {
    let b = with_cards(1);
    let id = Uid(100);
    let mut b = push(&b, id, MoveMode::Strict).unwrap();
    assert_eq!(find_card(&b, id), Some((1, 0)));
    b = push(&b, id, MoveMode::Strict).unwrap();
    b = push(&b, id, MoveMode::Strict).unwrap();
    assert_eq!(find_card(&b, id), Some((3, 0)));
    assert_eq!(
        push(&b, id, MoveMode::Strict),
        Err(BoardError::AtLastColumn)
    );
    b = pull(&b, id, MoveMode::Strict).unwrap();
    assert_eq!(find_card(&b, id), Some((2, 0)));
    let backlog = with_cards(1);
    assert_eq!(
        pull(&backlog, id, MoveMode::Strict),
        Err(BoardError::AtFirstColumn)
    );
}

#[test]
fn unknown_ids_are_reported_and_leave_the_board_alone() {
    let b = with_cards(2);
    assert_eq!(
        move_card(&b, Uid(999), DOING, 0, MoveMode::Strict),
        Err(BoardError::NoSuchCard(Uid(999)))
    );
    assert_eq!(
        move_card(&b, Uid(100), Uid(999), 0, MoveMode::Strict),
        Err(BoardError::NoSuchColumn(Uid(999)))
    );
    assert_eq!(
        add_card(&b, BACKLOG, card_new(Uid(100), "dup"), MoveMode::Strict),
        Err(BoardError::DuplicateId(Uid(100)))
    );
    assert_eq!(
        add_card(
            &b,
            BACKLOG,
            card_new(Uid(1), "clashes with a column"),
            MoveMode::Strict
        ),
        Err(BoardError::DuplicateId(BACKLOG))
    );
    assert_eq!(
        remove_card(&b, Uid(999)),
        Err(BoardError::NoSuchCard(Uid(999)))
    );
}
