//! Recording a run: persist events and, when the plan asks for it, update the schedule.

use rusqlite::Connection;
use studyfrog_core::event::EventKind;
use studyfrog_core::plan::{RunPlan, ScheduleEffect};
use studyfrog_core::review::Rating;
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::scheduler::Scheduler;
use studyfrog_core::settings::VaultSettings;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::StepOutput;
use studyfrog_rehearsal::session::Session;
use studyfrog_store::error::{StoreError, sql_err};
use studyfrog_store::runs::{
    abort_unfinished_runs, append_events_numbered, insert_run, set_run_state,
};
use studyfrog_store::schedule::{
    insert_review_of, load_mem_state_in, load_sm2_state_in, save_mem_state_in, save_sm2_state_in,
};
use studyfrog_store::stack_scope::{holders_of, rated_stacks, stack_home};
use studyfrog_store::telemetry::{TelemetryPoint, record_telemetry};

use studyfrog_md::ulid::{compose_ulid, format_ulid};
use studyfrog_rehearsal::queue::candidate::budget_unlimited;

pub use crate::rating_timing::RatingTiming;

use crate::create::IdSource;
use crate::day::DayWindow;
use crate::familiarity::{retime_fsrs, retime_sm2};
use crate::format_compare::plan_run_formats;
use crate::format_log::log_rating;
use crate::queue::{NewRun, new_run};
use crate::schedule::{apply_rating_calibrated, apply_rating_sm2, observed_difficulties};
use crate::session::{ServiceError, VaultSession, current_settings};
use crate::settings::{params_for, scheduler_for};

/// Store a new run and its queue.
pub fn begin_run(conn: &Connection, run: &Run) -> Result<(), StoreError> {
    insert_run(conn, run)
}

/// What `record_step` needs to know about the run: its identity, what it does to the schedule and
/// its lifecycle state after the step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepContext {
    /// The run.
    pub run: Uid,
    /// Whether ratings change the schedule.
    pub effect: ScheduleEffect,
    /// Lifecycle state after the step.
    pub state: RunState,
    /// For a rating: how long the answer was on screen and how long it should take to read.
    pub timing: Option<RatingTiming>,
}

/// The context of a session after a step.
pub fn step_context(session: &Session) -> StepContext {
    StepContext {
        run: session.run.uid,
        effect: session.run.plan.effect,
        state: session.run.state,
        timing: None,
    }
}

/// Persist one engine step in a single transaction: events, lifecycle state, and (for
/// `UpdateSchedule` plans) a review plus new schedule state per rating, through each item's own
/// scheduler. `now` is the wall-clock time of the step.
pub fn record_step(
    conn: &mut Connection,
    ctx: &StepContext,
    out: &StepOutput,
    now: UnixMs,
    vault: &VaultSettings,
) -> Result<(), StoreError> {
    let tx = conn.transaction().map_err(sql_err)?;
    let stored = append_events_numbered(&tx, &out.events)?;
    let started = stored
        .iter()
        .any(|e| e.kind == EventKind::RunStarted)
        .then_some(now);
    set_run_state(&tx, ctx.run, ctx.state, started)?;
    for e in &stored {
        if let (EventKind::ItemRated(rating), Some(item)) = (&e.kind, e.item) {
            // A custom run's graph decides whether the item comes back; a built-in run requeues on Again.
            let back = crate::learn_run::record_rating(&tx, ctx.run, item, *rating, now)?;
            let back_in_run = match back {
                None => *rating == Rating::Again,
                Some(b) => b != studyfrog_rehearsal::learn_path::Back::Out,
            };
            if back_in_run {
                let run_id = format_ulid(ctx.run);
                let item_id = format_ulid(item);
                let pos: i64 = tx
                    .query_row(
                        "SELECT COALESCE(MAX(pos) + 1, 0) FROM run_queue WHERE run_uid = ?1",
                        [&run_id],
                        |r| r.get(0),
                    )
                    .unwrap_or(0);
                let _ = tx.execute(
                    "INSERT INTO run_queue (run_uid, pos, item_uid) VALUES (?1, ?2, ?3)",
                    rusqlite::params![run_id, pos, item_id],
                );
            }
            if ctx.effect == ScheduleEffect::UpdateSchedule {
                let stacks = rated_stacks(&tx, ctx.run, item)?;
                rate_item_in(&tx, (item, &stacks), (*rating, ctx.timing), now, vault)?;
            }
            let scheduled = ctx.effect == ScheduleEffect::UpdateSchedule;
            log_rating(
                &tx, ctx.run, item, *rating, ctx.timing, scheduled, now, vault,
            )?;
        }
    }
    tx.commit().map_err(sql_err)
}

/// A rating outside any run (the assistant's exam): it counts in every stack that holds the item.
pub(crate) fn rate_item(
    conn: &Connection,
    item: Uid,
    given: (Rating, Option<RatingTiming>),
    now: UnixMs,
    vault: &VaultSettings,
) -> Result<(), StoreError> {
    let stacks = holders_of(conn, item)?;
    rate_item_in(conn, (item, &stacks), given, now, vault)
}

/// One rating, written as one review and one new memory state for every stack in `stacks`, each with that stack's
/// own scheduler, retention and history.
pub(crate) fn rate_item_in(
    conn: &Connection,
    (item, stacks): (Uid, &[Uid]),
    given: (Rating, Option<RatingTiming>),
    now: UnixMs,
    vault: &VaultSettings,
) -> Result<(), StoreError> {
    let mut first = None;
    for stack in stacks {
        let id = rate_in_stack(conn, (item, *stack, first), given, now, vault)?;
        first = first.or(Some(id));
    }
    if let Some(t) = given.1 {
        record_telemetry(
            conn,
            &TelemetryPoint {
                item,
                reviewed_at_ms: now.0,
                latency_ms: t.latency_ms,
                dwell_ms: t.dwell_ms,
                semantic_score: t.semantic.map(|s| s.clamp(0.0, 1.0)),
                text_complexity: t.text_words,
            },
        )?;
    }
    Ok(())
}

fn rate_in_stack(
    conn: &Connection,
    (item, stack, first): (Uid, Uid, Option<i64>),
    (rating, timing): (Rating, Option<RatingTiming>),
    now: UnixMs,
    vault: &VaultSettings,
) -> Result<i64, StoreError> {
    let key = (item, stack);
    let home = stack_home(conn, stack)?;
    let timed = timing.map(|t| (t.answer_ms, t.expected_ms));
    let given = (item, rating, timing);
    match scheduler_for(vault, home.as_ref()) {
        Scheduler::Fsrs => {
            let params = params_for(vault, home.and_then(|h| h.request_retention));
            let prev = load_mem_state_in(conn, key)?;
            let observed = if prev.is_none() && vault.calibrated_start {
                observed_difficulties(conn)?
            } else {
                Vec::new()
            };
            let (review, mut mem) =
                apply_rating_calibrated(prev.as_ref(), item, rating, now, &params, &observed);
            retime_fsrs(conn, &mut mem, given, (&params, vault, home.as_ref()))?;
            let id = insert_review_of(conn, &review, (stack, first), timed)?;
            save_mem_state_in(conn, key, &mem).map(|()| id)
        }
        Scheduler::Sm2 => {
            let prev = load_sm2_state_in(conn, key)?;
            let max = vault.maximum_interval_days;
            let (review, mut state) = apply_rating_sm2(prev.as_ref(), item, rating, now, max);
            retime_sm2(conn, &mut state, given, (vault, home.as_ref()))?;
            let id = insert_review_of(conn, &review, (stack, first), timed)?;
            save_sm2_state_in(conn, key, &state).map(|()| id)
        }
    }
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
