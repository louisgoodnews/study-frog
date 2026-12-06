//! Adding to full columns, editing cards, and editing columns without losing cards.

use super::{BACKLOG, DOING, DONE, board, with_cards};
use studyfrog_board::edit::{
    add_card, add_column, edit_column, move_column, remove_card, remove_column, update_card,
};
use studyfrog_board::model::{
    Board, BoardError, MoveMode, card_count, card_new, find_card, over_limit,
};
use studyfrog_board::moves::push;
use studyfrog_core::uid::Uid;

#[test]
fn adding_to_a_full_column_follows_the_mode() {
    let mut b = board();
    for i in 0..3 {
        b = add_card(&b, DOING, card_new(Uid(10 + i), "x"), MoveMode::Strict).unwrap();
    }
    assert!(matches!(
        add_card(&b, DOING, card_new(Uid(20), "y"), MoveMode::Strict),
        Err(BoardError::WipLimit { .. })
    ));
    assert_eq!(
        over_limit(&add_card(&b, DOING, card_new(Uid(20), "y"), MoveMode::Force).unwrap()),
        [DOING]
    );
}

#[test]
fn editing_cards_keeps_their_place_and_id() {
    let b = with_cards(3);
    let b = update_card(&b, Uid(101), |c| {
        c.title = "renamed".into();
        c.points = Some(5);
        c.stack = Some(Uid(7));
        c.id = Uid(555); // an attempt to change the identity is ignored
    })
    .unwrap();
    assert_eq!(find_card(&b, Uid(101)), Some((0, 1)));
    let card = &b.columns[0].cards[1];
    assert_eq!(
        (card.title.as_str(), card.points, card.stack),
        ("renamed", Some(5), Some(Uid(7)))
    );
    assert_eq!(card_count(&remove_card(&b, Uid(101)).unwrap()), 2);
}

#[test]
fn column_editing_never_loses_cards() {
    let mut b = with_cards(4);
    b = push(&b, Uid(100), MoveMode::Strict).unwrap();
    b = add_column(&b, Uid(9), "Blocked", Some(1), 2).unwrap();
    assert_eq!(
        b.columns
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        ["Backlog", "Doing", "Blocked", "Review", "Done"]
    );
    b = edit_column(&b, DOING, "In progress", Some(0)).unwrap();
    assert_eq!(
        over_limit(&b),
        [DOING],
        "lowering a limit below the count flags the column, it does not move cards"
    );
    b = remove_column(&b, DOING).unwrap();
    assert_eq!(card_count(&b), 4);
    assert_eq!(
        find_card(&b, Uid(100)).map(|p| p.0),
        Some(0),
        "cards of a removed column go to the previous one"
    );
    b = move_column(&b, DONE, 0).unwrap();
    assert_eq!(b.columns[0].id, DONE);
    assert_eq!(
        remove_column(
            &Board {
                columns: vec![b.columns[0].clone()]
            },
            DONE
        ),
        Err(BoardError::LastRemainingColumn)
    );
    let first = remove_column(&with_cards(2), BACKLOG).unwrap();
    assert_eq!(
        card_count(&first),
        2,
        "removing the first column hands its cards to the next"
    );
}
