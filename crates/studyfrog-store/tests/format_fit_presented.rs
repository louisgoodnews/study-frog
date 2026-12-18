#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The format an item was presented in during a run (STORY-0329): the last conversion of that run.

use studyfrog_core::format_fit::FitFormat;
use studyfrog_core::uid::Uid;
use studyfrog_store::db::open_memory;
use studyfrog_store::format_fit::{Conversion, insert_conversion};
use studyfrog_store::format_fit_presented::presented_fit;
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

#[test]
fn the_presented_format_follows_the_last_conversion_of_that_run_only() {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    let c = |from, to, run| Conversion {
        folder: "chem",
        item: Uid(42),
        from,
        to,
        run: Some(Uid(run)),
        now_ms: 1,
    };
    insert_conversion(&conn, &c(FitFormat::Card, FitFormat::Question, 7)).unwrap();
    insert_conversion(&conn, &c(FitFormat::Question, FitFormat::Card, 7)).unwrap();
    insert_conversion(&conn, &c(FitFormat::Card, FitFormat::Question, 8)).unwrap();
    assert_eq!(
        presented_fit(&conn, Uid(7), Uid(42)).unwrap(),
        Some(FitFormat::Card)
    );
    assert_eq!(
        presented_fit(&conn, Uid(8), Uid(42)).unwrap(),
        Some(FitFormat::Question)
    );
}

#[test]
fn an_item_not_in_the_index_has_no_presented_format_without_a_conversion() {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    assert_eq!(presented_fit(&conn, Uid(1), Uid(2)).unwrap(), None);
}
