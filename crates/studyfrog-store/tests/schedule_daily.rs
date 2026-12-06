#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Daily counts of a stack: distinct items, first review ever, within a day window.

mod common;

use common::vault::{card, stack, write};
use rusqlite::Connection;
use studyfrog_core::review::{Rating, Review};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::reindex::reindex;
use studyfrog_store::schedule::insert_review;
use studyfrog_store::schema::MIGRATIONS;
use studyfrog_store::settings::{DailyCounts, daily_counts};

fn db() -> Connection {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    conn
}

#[test]
fn daily_counts_use_distinct_items_and_the_first_review_ever() {
    let dir = common::temp_dir("counts");
    let r = &dir.path;
    write(r, "a/_stack.md", &stack(1, "A"));
    for id in [10, 11, 12, 13] {
        write(r, &format!("a/c{id}.md"), &card(id, "C", "q", "a"));
    }
    let mut conn = db();
    reindex(&mut conn, r).unwrap();
    let (start, end) = (1_000_000, 2_000_000);
    let review = |item: u128, at: i64| {
        insert_review(
            &conn,
            &Review {
                item: Uid(item),
                rating: Rating::Good,
                at: UnixMs(at),
                elapsed_days: 0.0,
            },
        )
        .unwrap();
    };
    review(10, start + 5); // new today, rated twice (an Again requeue): counts once
    review(10, start + 900);
    review(11, start - 10); // first review before the window ...
    review(11, start + 50); // ... reviewed again today: a review, not a new item
    review(12, end); // exactly at the end: outside the window
    review(13, start - 1); // before the window

    let counts = daily_counts(&conn, UnixMs(start), UnixMs(end)).unwrap();
    assert_eq!(counts.len(), 1);
    assert_eq!(
        counts[&Uid(1)],
        DailyCounts {
            new_done: 1,
            reviews_done: 1
        }
    );
    assert!(
        daily_counts(&conn, UnixMs(end + 1), UnixMs(end + 2))
            .unwrap()
            .is_empty()
    );
}
