//! Starting a run, recovering runs a crash left open, and telling whether a run is over.

use rusqlite::Connection;
use studyfrog_core::plan::RunPlan;
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::time::UnixMs;
use studyfrog_md::ulid::compose_ulid;
use studyfrog_rehearsal::queue::candidate::budget_unlimited;
use studyfrog_store::error::StoreError;
use studyfrog_store::runs::{abort_unfinished_runs, insert_run};

use crate::create::IdSource;
use crate::day::DayWindow;
use crate::format_compare::plan_run_formats;
use crate::queue::{NewRun, new_run};
use crate::session::{ServiceError, VaultSession, current_settings};

/// Store a new run and its queue.
pub fn begin_run(conn: &Connection, run: &Run) -> Result<(), StoreError> {
    insert_run(conn, run)
}

/// Call once at start-up: runs left open by a crash become aborted. Returns how many.
pub fn recover_runs(conn: &mut Connection) -> Result<usize, StoreError> {
    abort_unfinished_runs(conn)
}

/// True once a run can no longer change.
pub fn is_over(run: &Run) -> bool {
    matches!(run.state, RunState::Finished | RunState::Aborted)
}

/// Create and store a run: the queue comes from the index, the run id from `ids`, and the shuffle
/// seed from its random bytes (so a shuffled run can be reproduced from what is stored).
pub fn start_run(
    session: &VaultSession,
    plan: RunPlan,
    mode: RunMode,
    now: UnixMs,
    day: DayWindow,
    ids: IdSource,
) -> Result<Run, ServiceError> {
    let seed = u64::from_le_bytes([
        ids.random[0],
        ids.random[1],
        ids.random[2],
        ids.random[3],
        ids.random[4],
        ids.random[5],
        ids.random[6],
        ids.random[7],
    ]);
    let req = NewRun {
        plan: RunPlan { seed, ..plan },
        mode,
        uid: compose_ulid(ids.now_ms, ids.random),
        now,
        day,
        global_budget: budget_unlimited(),
    };
    let vault = current_settings(session);
    let run = new_run(&session.conn, req, &vault).map_err(ServiceError::Store)?;
    begin_run(&session.conn, &run).map_err(ServiceError::Store)?;
    plan_run_formats(session, &run, now.0)?;
    Ok(run)
}
