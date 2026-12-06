#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The pacing of a run is stored with it, and older runs read as free.

mod common;

use common::pacing::{db, run};
use studyfrog_core::pacing::Pacing;
use studyfrog_core::uid::Uid;
use studyfrog_store::migrate::migrate;
use studyfrog_store::runs::{insert_run, load_run};
use studyfrog_store::schema::MIGRATIONS;

#[test]
fn each_pacing_is_stored_and_read_back_with_its_seconds() {
    let conn = db(MIGRATIONS.len());
    for (i, pacing) in [
        Pacing::Free,
        Pacing::Countdown(900),
        Pacing::Countdown(60),
        Pacing::Countdown(10_800),
        Pacing::CountUp,
    ]
    .into_iter()
    .enumerate()
    {
        let stored = run(i as u128 + 1, pacing);
        insert_run(&conn, &stored).unwrap();
        assert_eq!(
            load_run(&conn, stored.uid).unwrap(),
            Some(stored.clone()),
            "{pacing:?}"
        );
    }
}

#[test]
fn a_run_made_before_pacing_existed_reads_as_free() {
    let before = MIGRATIONS
        .iter()
        .position(|m| m.name == "run pacing")
        .unwrap();
    let mut conn = db(before);
    conn.execute(
        "INSERT INTO run (uid, mode, state, started_at_ms, order_name, effect, seed, run_limit, requeue_again, filter_state, filter_diff_min, filter_diff_max, shuffle)
         VALUES (?1, 'flip', 'finished', NULL, 'due', 'update_schedule', 7, NULL, 1, 'any', NULL, NULL, 0)",
        [studyfrog_md::ulid::format_ulid(Uid(42))],
    )
    .unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    let old = load_run(&conn, Uid(42)).unwrap().unwrap();
    assert_eq!(old.plan.pacing, Pacing::Free);
}

#[test]
fn the_table_refuses_a_countdown_outside_the_limits_and_an_unknown_word() {
    let conn = db(MIGRATIONS.len());
    assert!(insert_run(&conn, &run(1, Pacing::Countdown(59))).is_err());
    assert!(insert_run(&conn, &run(2, Pacing::Countdown(10_801))).is_err());
    insert_run(&conn, &run(3, Pacing::Free)).unwrap();
    assert!(
        conn.execute("UPDATE run SET pacing = 'stopwatch'", [])
            .is_err(),
        "an unknown word"
    );
}
