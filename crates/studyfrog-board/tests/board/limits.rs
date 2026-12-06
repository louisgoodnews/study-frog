//! Strict and forced WIP limits, and reordering inside a full column.

use super::{DOING, titles, with_cards};
use studyfrog_board::model::{BoardError, MoveMode, card_count, over_limit};
use studyfrog_board::moves::{move_card, push, shift};
use studyfrog_core::uid::Uid;

#[test]
fn strict_moves_respect_the_limit_and_force_does_not() {
    let mut b = with_cards(5);
    for i in 0..3 {
        b = push(&b, Uid(100 + i), MoveMode::Strict).unwrap();
    }
    assert_eq!(
        titles(&b, 1),
        ["t2", "t1", "t0"],
        "pushed cards go to the top"
    );
    let refused = push(&b, Uid(103), MoveMode::Strict);
    assert_eq!(
        refused,
        Err(BoardError::WipLimit {
            column: DOING,
            limit: 3
        })
    );
    assert_eq!(card_count(&b), 5);

    let forced = push(&b, Uid(103), MoveMode::Force).unwrap();
    assert_eq!(
        over_limit(&forced),
        [DOING],
        "a forced move is visible as over the limit"
    );
    assert_eq!(titles(&forced, 1).len(), 4);
}

#[test]
fn reordering_inside_a_full_column_is_always_allowed() {
    let mut b = with_cards(3);
    for i in 0..3 {
        b = push(&b, Uid(100 + i), MoveMode::Strict).unwrap();
    }
    let moved = move_card(&b, Uid(100), DOING, 0, MoveMode::Strict).unwrap();
    assert_eq!(titles(&moved, 1), ["t0", "t2", "t1"]);
    assert_eq!(
        titles(&shift(&moved, Uid(100), 1).unwrap(), 1),
        ["t2", "t0", "t1"]
    );
    assert_eq!(
        titles(&shift(&moved, Uid(100), -5).unwrap(), 1),
        ["t0", "t2", "t1"],
        "shifting clamps at the top"
    );
}
