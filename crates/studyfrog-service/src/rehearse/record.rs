//! Persists one engine step: its events, the run state, and the schedule and log of each rating.

use rusqlite::Connection;
use studyfrog_core::event::EventKind;
use studyfrog_core::plan::ScheduleEffect;
use studyfrog_core::review::Rating;
use studyfrog_core::settings::VaultSettings;
use studyfrog_core::time::UnixMs;
use studyfrog_md::ulid::format_ulid;
use studyfrog_rehearsal::input::StepOutput;
use studyfrog_store::error::{StoreError, sql_err};
use studyfrog_store::runs::{append_events_numbered, set_run_state};
use studyfrog_store::stack_scope::rated_stacks;

use crate::format_log::log_rating;

use super::context::StepContext;
use super::rating::rate_item_in;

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
        if let (EventKind::ItemRated(pressed), Some(item)) = (&e.kind, e.item) {
            // The rating saved and scheduled: lower by one step when the hint was opened (STORY-0326).
            let rating = out.saved_rating.unwrap_or(*pressed);
            // A custom run's graph decides whether the item comes back; a built-in run requeues on Again.
            let back = crate::learn_run::record_rating(&tx, ctx.run, item, rating, now)?;
            let back_in_run = match back {
                None => rating == Rating::Again,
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
                // The rating was made with the hint open exactly when the engine saved a lowered rating (DEC-0097).
                let hinted = out.saved_rating.is_some();
                rate_item_in(
                    &tx,
                    (item, &stacks),
                    (rating, ctx.timing, hinted),
                    now,
                    vault,
                )?;
            }
            let scheduled = ctx.effect == ScheduleEffect::UpdateSchedule;
            log_rating(
                &tx, ctx.run, item, rating, ctx.timing, scheduled, now, vault,
            )?;
        }
    }
    tx.commit().map_err(sql_err)
}
