//! Changing a run's state, and aborting the runs left unfinished after a crash.

use super::codec::uid_of;
use super::events::append_events;
use super::events::next_seq;
use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, params};
use studyfrog_core::event::RunEvent;
use studyfrog_core::run::{RunState, run_state_name};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

/// Record a lifecycle change (and the wall-clock start, when it happens).
pub fn set_run_state(
    conn: &Connection,
    run: Uid,
    state: RunState,
    started_at: Option<UnixMs>,
) -> Result<(), StoreError> {
    conn.execute(
        "UPDATE run SET state = ?2, started_at_ms = COALESCE(?3, started_at_ms) WHERE uid = ?1",
        params![
            format_ulid(run),
            run_state_name(state),
            started_at.map(|t| t.0)
        ],
    )
    .map(drop)
    .map_err(sql_err)
}

/// Crash recovery: every run still idle, running or paused becomes aborted and its log is closed
/// with a `run_aborted` event. Returns how many runs were recovered.
pub fn abort_unfinished_runs(conn: &mut Connection) -> Result<usize, StoreError> {
    let tx = conn.transaction().map_err(sql_err)?;
    let unfinished: Vec<String> = {
        let mut stmt = tx
            .prepare("SELECT uid FROM run WHERE state IN ('idle', 'running', 'paused')")
            .map_err(sql_err)?;
        stmt.query_map([], |r| r.get(0))
            .map_err(sql_err)?
            .collect::<Result<_, _>>()
            .map_err(sql_err)?
    };
    for text in &unfinished {
        let run = uid_of(text)?;
        let last_t: u32 = tx
            .query_row(
                "SELECT COALESCE(MAX(t_ms), 0) FROM run_event WHERE run_uid = ?1",
                [text],
                |r| r.get(0),
            )
            .map_err(sql_err)?;
        let closing = RunEvent {
            run,
            seq: next_seq(&tx, run)?,
            t_ms: last_t,
            item: None,
            kind: studyfrog_core::event::EventKind::RunAborted,
        };
        append_events(&tx, &[closing])?;
        set_run_state(&tx, run, RunState::Aborted, None)?;
    }
    tx.commit().map_err(sql_err)?;
    Ok(unfinished.len())
}
