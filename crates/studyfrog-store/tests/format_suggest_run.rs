#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The first tries of one run, with the conversions made in it (STORY-0329 criterion 7).

use rusqlite::Connection;
use studyfrog_core::format_compare::ComparedFormat;
use studyfrog_core::format_fit::FitFormat;
use studyfrog_core::uid::Uid;
use studyfrog_store::db::open_memory;
use studyfrog_store::format_compare::{OutcomeKind, OutcomeRow, insert_outcome_row};
use studyfrog_store::format_fit::{Conversion, insert_conversion};
use studyfrog_store::format_suggest_run::run_first_tries;
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

fn conn() -> Connection {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    conn
}

fn try_in(
    conn: &Connection,
    run: Uid,
    item: u128,
    format: FitFormat,
    correct: bool,
    latency: Option<u32>,
) {
    insert_outcome_row(
        conn,
        &OutcomeRow {
            folder: "chem",
            item: Uid(item),
            format: ComparedFormat::Flip,
            correct,
            kind: OutcomeKind::FirstTry,
            run: Some(run),
            latency_ms: latency,
            due_ms: None,
            item_format: Some(format),
            now_ms: 10 + item as i64,
        },
    )
    .unwrap();
}

#[test]
fn a_run_reports_its_first_tries_with_the_conversion_made_in_it() {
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
            now_ms: 1,
        },
    )
    .unwrap();
    try_in(&s, run, 5, FitFormat::Question, true, Some(800));
    try_in(&s, run, 6, FitFormat::Card, false, Some(2000));
    try_in(&s, Uid(7), 8, FitFormat::Card, true, Some(900));

    let rows = run_first_tries(&s, run).unwrap();
    assert_eq!(rows.len(), 2, "the other run's try is left out");
    assert_eq!(rows[0].item, Uid(5));
    assert_eq!(rows[0].item_format, FitFormat::Question);
    assert_eq!(
        rows[0].conversion,
        Some((FitFormat::Card, FitFormat::Question))
    );
    assert_eq!(rows[0].latency_ms, Some(800));
    assert!(rows[0].correct);
    assert_eq!(rows[1].item, Uid(6));
    assert_eq!(rows[1].conversion, None, "an item not converted in the run");
    assert!(!rows[1].correct);
}
