//! Fixture helpers shared by the run tests: a database, a run and an event.

use rusqlite::Connection;
use studyfrog_core::event::{EventKind, RunEvent};
use studyfrog_core::plan::RunPlan;
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::uid::Uid;
use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

pub(super) fn db() -> Connection {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    conn
}

pub(super) fn run(uid: u128, plan: RunPlan) -> Run {
    Run {
        uid: Uid(uid),
        mode: RunMode::Answer,
        plan,
        queue: vec![Uid(5), Uid(6), Uid(7)],
        state: RunState::Idle,
        started_at: None,
    }
}

pub(super) fn ev(run: u128, seq: u32, t_ms: u32, item: Option<u128>, kind: EventKind) -> RunEvent {
    RunEvent {
        run: Uid(run),
        seq,
        t_ms,
        item: item.map(Uid),
        kind,
    }
}
