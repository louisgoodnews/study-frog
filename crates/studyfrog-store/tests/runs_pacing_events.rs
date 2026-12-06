#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A crash keeps a run's pacing and events, and the time-up event is stored and read back.

mod common;

use common::pacing::{db, run};
use studyfrog_core::event::{EventKind, RunEvent};
use studyfrog_core::pacing::Pacing;
use studyfrog_core::run::RunState;
use studyfrog_core::uid::Uid;
use studyfrog_store::runs::{
    abort_unfinished_runs, append_events, insert_run, load_events, load_run,
};
use studyfrog_store::schema::MIGRATIONS;

#[test]
fn a_crash_marks_the_run_aborted_and_keeps_its_pacing_and_its_events() {
    let mut conn = db(MIGRATIONS.len());
    for (uid, pacing) in [(1, Pacing::Countdown(300)), (2, Pacing::CountUp)] {
        let mut r = run(uid, pacing);
        r.state = RunState::Running;
        insert_run(&conn, &r).unwrap();
        conn.execute(
            "UPDATE run SET state = 'running' WHERE uid = ?1",
            [studyfrog_md::ulid::format_ulid(r.uid)],
        )
        .unwrap();
        let events = [
            RunEvent {
                run: r.uid,
                seq: 0,
                t_ms: 0,
                item: None,
                kind: EventKind::RunStarted,
            },
            RunEvent {
                run: r.uid,
                seq: 1,
                t_ms: 100,
                item: Some(Uid(5)),
                kind: EventKind::ItemShown,
            },
        ];
        append_events(&conn, &events).unwrap();
    }
    assert_eq!(abort_unfinished_runs(&mut conn).unwrap(), 2);
    let first = load_run(&conn, Uid(1)).unwrap().unwrap();
    assert_eq!(
        (first.state, first.plan.pacing),
        (RunState::Aborted, Pacing::Countdown(300))
    );
    let second = load_run(&conn, Uid(2)).unwrap().unwrap();
    assert_eq!(
        (second.state, second.plan.pacing),
        (RunState::Aborted, Pacing::CountUp)
    );
    assert!(load_events(&conn, Uid(1)).unwrap().len() >= 2);
}

#[test]
fn the_time_up_event_is_stored_and_read_back() {
    let conn = db(MIGRATIONS.len());
    let r = run(1, Pacing::Countdown(120));
    insert_run(&conn, &r).unwrap();
    let events = [
        RunEvent {
            run: r.uid,
            seq: 0,
            t_ms: 0,
            item: None,
            kind: EventKind::RunStarted,
        },
        RunEvent {
            run: r.uid,
            seq: 1,
            t_ms: 120_000,
            item: Some(Uid(5)),
            kind: EventKind::TimeUp,
        },
        RunEvent {
            run: r.uid,
            seq: 2,
            t_ms: 120_000,
            item: None,
            kind: EventKind::RunFinished,
        },
    ];
    append_events(&conn, &events).unwrap();
    assert_eq!(load_events(&conn, r.uid).unwrap(), events);
}
