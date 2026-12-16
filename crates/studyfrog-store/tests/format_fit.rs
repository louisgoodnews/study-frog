#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The card and question conversion log and the per-item first-try reads (STORY-0329).

use rusqlite::Connection;
use studyfrog_core::format_compare::ComparedFormat;
use studyfrog_core::format_fit::FitFormat;
use studyfrog_core::uid::Uid;
use studyfrog_store::db::open_memory;
use studyfrog_store::format_compare::{OutcomeKind, OutcomeRow, insert_outcome_row};
use studyfrog_store::format_fit::{
    Conversion, conversion_count, insert_conversion, item_first_tries,
};
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

fn conn() -> Connection {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    conn
}

fn first_try(conn: &Connection, item: u128, format: Option<FitFormat>, correct: bool) {
    insert_outcome_row(
        conn,
        &OutcomeRow {
            folder: "chem",
            item: Uid(item),
            format: ComparedFormat::Flip,
            correct,
            kind: OutcomeKind::FirstTry,
            run: None,
            latency_ms: None,
            due_ms: None,
            item_format: format,
            now_ms: 1,
        },
    )
    .unwrap();
}

#[test]
fn conversions_are_logged_with_both_formats_and_the_run() {
    let s = conn();
    let run = Uid(99);
    insert_conversion(
        &s,
        &Conversion {
            folder: "chem",
            item: Uid(5),
            from: FitFormat::Card,
            to: FitFormat::Question,
            run: Some(run),
            now_ms: 10,
        },
    )
    .unwrap();
    insert_conversion(
        &s,
        &Conversion {
            folder: "chem",
            item: Uid(5),
            from: FitFormat::Question,
            to: FitFormat::Card,
            run: None,
            now_ms: 11,
        },
    )
    .unwrap();
    assert_eq!(conversion_count(&s, "chem", Uid(5)).unwrap(), 2);
    assert_eq!(conversion_count(&s, "chem", Uid(6)).unwrap(), 0);
    let (from, to, run_uid): (String, String, Option<String>) = s
        .query_row(
            "SELECT from_format, to_format, run_uid FROM format_conversion ORDER BY id LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!((from.as_str(), to.as_str()), ("card", "question"));
    assert_eq!(run_uid, Some(run.0.to_string()));
}

#[test]
fn first_tries_of_one_item_are_read_by_format_and_outcomes_without_a_format_are_left_out() {
    let s = conn();
    first_try(&s, 1, Some(FitFormat::Card), true);
    first_try(&s, 1, Some(FitFormat::Question), false);
    first_try(&s, 1, None, true);
    first_try(&s, 2, Some(FitFormat::Card), true);
    let rows = item_first_tries(&s, "chem", Uid(1)).unwrap();
    assert_eq!(
        rows,
        [(FitFormat::Card, true), (FitFormat::Question, false)]
    );
    assert!(item_first_tries(&s, "other", Uid(1)).unwrap().is_empty());
}
