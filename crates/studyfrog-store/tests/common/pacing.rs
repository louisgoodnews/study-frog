//! Helpers for the run pacing tests: a database at a schema version and a flip run.

use rusqlite::Connection;
use studyfrog_core::pacing::Pacing;
use studyfrog_core::plan::{RunPlan, plan_spaced};
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::uid::Uid;
use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

/// An in-memory database migrated to the first `upto` schema steps.
pub fn db(upto: usize) -> Connection {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, &MIGRATIONS[..upto]).unwrap();
    conn
}

/// A flip run with the given pacing and a two-item queue.
pub fn run(uid: u128, pacing: Pacing) -> Run {
    Run {
        uid: Uid(uid),
        mode: RunMode::Flip,
        plan: RunPlan {
            pacing,
            ..plan_spaced()
        },
        queue: vec![Uid(5), Uid(6)],
        state: RunState::Idle,
        started_at: None,
    }
}
