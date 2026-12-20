#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The `hinted` column of reviews (DEC-0097): a round trip, and the default for reviews written without it.

use rusqlite::Connection;
use studyfrog_core::review::{Rating, Review};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::reviews::{insert_review_of, load_reviews};
use studyfrog_store::reviews_hinted::{load_hinted_by_stack, load_hinted_in, load_hinted_once};
use studyfrog_store::schema::MIGRATIONS;

fn db() -> Connection {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    conn
}

fn review(item: Uid, rating: Rating, at: i64) -> Review {
    Review {
        item,
        rating,
        at: UnixMs(at),
        elapsed_days: 1.0,
    }
}

#[test]
fn the_hinted_flag_round_trips_and_defaults_to_unhinted() {
    let conn = db();
    let (item, stack) = (Uid(1), Uid(7));
    insert_review_of(
        &conn,
        &review(item, Rating::Good, 1_000),
        (stack, None),
        None,
        false,
    )
    .unwrap();
    insert_review_of(
        &conn,
        &review(item, Rating::Hard, 2_000),
        (stack, None),
        None,
        true,
    )
    .unwrap();

    // The rating itself comes back unchanged, hinted or not.
    let back = load_reviews(&conn, item).unwrap();
    assert_eq!(
        back.iter().map(|r| r.rating).collect::<Vec<_>>(),
        vec![Rating::Good, Rating::Hard]
    );

    // Only the hinted review's time is read back, for the stack and for the item.
    assert_eq!(
        load_hinted_in(&conn, (item, stack)).unwrap(),
        vec![UnixMs(2_000)]
    );
    assert_eq!(
        load_hinted_by_stack(&conn).unwrap().get(&(item, stack)),
        Some(&vec![UnixMs(2_000)])
    );
    assert_eq!(
        load_hinted_once(&conn).unwrap().get(&item),
        Some(&vec![UnixMs(2_000)])
    );
}

#[test]
fn a_review_without_a_hint_is_never_read_as_hinted() {
    let conn = db();
    let (item, stack) = (Uid(2), Uid(7));
    insert_review_of(
        &conn,
        &review(item, Rating::Easy, 5_000),
        (stack, None),
        None,
        false,
    )
    .unwrap();
    assert!(load_hinted_in(&conn, (item, stack)).unwrap().is_empty());
    assert!(load_hinted_once(&conn).unwrap().is_empty());
}
