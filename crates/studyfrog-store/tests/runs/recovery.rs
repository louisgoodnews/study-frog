//! Crash recovery of unfinished runs.

use super::helpers::db;
use super::helpers::ev;
use super::helpers::run;
use studyfrog_core::event::EventKind;
use studyfrog_core::plan::plan_spaced;
use studyfrog_core::run::RunState;
use studyfrog_core::uid::Uid;
use studyfrog_store::runs::{
    abort_unfinished_runs, append_events, insert_run, load_events, load_run,
};

#[test]
fn crash_recovery_aborts_unfinished_runs_and_closes_their_logs() {
    let mut conn = db();
    for (uid, state) in [
        (1, RunState::Running),
        (2, RunState::Paused),
        (3, RunState::Finished),
    ] {
        let mut r = run(uid, plan_spaced());
        r.state = state;
        insert_run(&conn, &r).unwrap();
    }
    append_events(
        &conn,
        &[
            ev(1, 0, 0, None, EventKind::RunStarted),
            ev(1, 1, 40, Some(5), EventKind::ItemShown),
        ],
    )
    .unwrap();

    assert_eq!(abort_unfinished_runs(&mut conn).unwrap(), 2);
    assert_eq!(
        load_run(&conn, Uid(1)).unwrap().unwrap().state,
        RunState::Aborted
    );
    assert_eq!(
        load_run(&conn, Uid(2)).unwrap().unwrap().state,
        RunState::Aborted
    );
    assert_eq!(
        load_run(&conn, Uid(3)).unwrap().unwrap().state,
        RunState::Finished
    );
    let log = load_events(&conn, Uid(1)).unwrap();
    assert_eq!(
        log.last().unwrap(),
        &ev(1, 2, 40, None, EventKind::RunAborted)
    );
    assert_eq!(
        load_events(&conn, Uid(2)).unwrap(),
        [ev(2, 0, 0, None, EventKind::RunAborted)]
    );
    assert_eq!(abort_unfinished_runs(&mut conn).unwrap(), 0, "idempotent");
}
