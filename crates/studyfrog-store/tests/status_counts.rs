#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The roll-up of item status counts over a stack and everything below it.

mod common;

use common::vault::{card, stack, write};
use studyfrog_core::review::{Rating, Review};
use studyfrog_core::status::Status;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::reindex::reindex;
use studyfrog_store::schedule::insert_review;
use studyfrog_store::schema::MIGRATIONS;

#[test]
fn the_roll_up_counts_a_stack_and_everything_below_it_by_the_effective_status() {
    use studyfrog_core::status::STATUSES;
    use studyfrog_store::overview::status_counts;
    let dir = common::temp_dir("status-counts");
    let r = &dir.path;
    write(r, "a/_stack.md", &stack(1, "A"));
    write(r, "a/b/_stack.md", &stack(2, "B"));
    write(r, "a_b/_stack.md", &stack(3, "Not below A"));
    write(r, "a/x.md", &card(10, "X", "q", "a"));
    write(r, "a/b/y.md", &card(11, "Y", "q", "a"));
    write(
        r,
        "a/b/z.md",
        &card(12, "Z", "q", "a").replace("title: Z\n", "title: Z\nstatus: paused\n"),
    );
    write(r, "a_b/w.md", &card(13, "W", "q", "a"));
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    reindex(&mut conn, r).unwrap();
    let review = Review {
        item: Uid(11),
        rating: Rating::Good,
        at: UnixMs(1),
        elapsed_days: 0.0,
    };
    insert_review(&conn, &review).unwrap();
    let counts = status_counts(&conn, "a").unwrap();
    assert_eq!(
        counts.iter().map(|(s, _)| *s).collect::<Vec<_>>(),
        STATUSES,
        "menu order"
    );
    let n = |s: Status| counts.iter().find(|(x, _)| *x == s).unwrap().1;
    assert_eq!(
        (
            n(Status::New),
            n(Status::Learning),
            n(Status::Paused),
            n(Status::Done)
        ),
        (1, 1, 1, 0)
    );
    assert_eq!(
        status_counts(&conn, "a/b")
            .unwrap()
            .iter()
            .map(|(_, n)| n)
            .sum::<u32>(),
        2
    );
    assert_eq!(
        status_counts(&conn, "missing")
            .unwrap()
            .iter()
            .map(|(_, n)| n)
            .sum::<u32>(),
        0
    );
    let total_a: u32 = counts.iter().map(|(_, n)| n).sum();
    assert_eq!(
        total_a, 3,
        "a_b is not below a, although _ is a LIKE wildcard"
    );
}
