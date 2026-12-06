#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The board in SQLite: a saved board round-trips with its columns, limits, cards and order.

use rusqlite::Connection;
use studyfrog_board::edit::add_card;
use studyfrog_board::model::{Board, MoveMode, board_default, card_new};
use studyfrog_board::moves::push;
use studyfrog_core::uid::Uid;
use studyfrog_store::board_store::{load_board, save_board};
use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

fn db() -> Connection {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    conn
}

fn sample_board() -> Board {
    let mut b = board_default([Uid(1), Uid(2), Uid(3), Uid(4)]);
    for i in 0..5 {
        b = add_card(
            &b,
            Uid(1),
            card_new(Uid(100 + i), &format!("task {i}")),
            MoveMode::Strict,
        )
        .unwrap();
    }
    b = push(&b, Uid(102), MoveMode::Strict).unwrap();
    b = push(&b, Uid(100), MoveMode::Strict).unwrap();
    add_card(
        &b,
        Uid(3),
        studyfrog_board::model::Card {
            stack: Some(Uid(9)),
            points: Some(5),
            notes: "n\nm".into(),
            ..card_new(Uid(200), "linked")
        },
        MoveMode::Strict,
    )
    .unwrap()
}

#[test]
fn the_board_round_trips_with_columns_limits_cards_and_order() {
    let mut conn = db();
    assert_eq!(load_board(&conn).unwrap(), None, "nothing saved yet");
    let b = sample_board();
    save_board(&mut conn, &b).unwrap();
    assert_eq!(load_board(&conn).unwrap(), Some(b.clone()));

    let moved = push(&b, Uid(200), MoveMode::Strict).unwrap();
    save_board(&mut conn, &moved).unwrap();
    assert_eq!(
        load_board(&conn).unwrap(),
        Some(moved),
        "saving replaces the previous board entirely"
    );
    let cards: i64 = conn
        .query_row("SELECT COUNT(*) FROM board_card", [], |r| r.get(0))
        .unwrap();
    assert_eq!(cards, 6);
}
