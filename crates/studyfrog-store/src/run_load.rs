//! Loading runs, their queues, filters and event logs.

use rusqlite::Connection;
use studyfrog_core::pacing::pacing_from_parts;
use studyfrog_core::plan::{
    DifficultyRange, ItemFilter, RunPlan, effect_from_name, order_from_name, state_filter_from_name,
};
use studyfrog_core::run::{Run, run_mode_from_name, run_state_from_name};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

use crate::error::{StoreError, sql_err};
use crate::runs::corrupt;

pub use crate::run_load_lists::load_events;
use crate::run_load_lists::{load_kinds, load_queue, load_stacks, load_tags};

/// Raw columns of a `run` row.
struct RunRow {
    mode: String,
    state: String,
    started_at: Option<i64>,
    order: String,
    effect: String,
    seed: i64,
    limit: Option<u32>,
    requeue: bool,
    filter_state: String,
    diff: (Option<f32>, Option<f32>),
    shuffle: bool,
    pacing: String,
    countdown: Option<u32>,
    fam_below: Option<f32>,
    typed_sample: Option<u8>,
    cloze: bool,
}

/// Reads the row of one exam or practice run by id, or None when there is no such run.
fn read_run_row(conn: &Connection, uid: Uid) -> Result<Option<RunRow>, StoreError> {
    let sql =
        "SELECT mode, state, started_at_ms, order_name, effect, seed, run_limit, requeue_again,
                      filter_state, filter_diff_min, filter_diff_max, shuffle, pacing, countdown_secs, filter_fam_below, typed_sample, filter_cloze FROM run WHERE uid = ?1";
    let found = conn.query_row(sql, [format_ulid(uid)], |r| {
        Ok(RunRow {
            mode: r.get(0)?,
            state: r.get(1)?,
            started_at: r.get(2)?,
            order: r.get(3)?,
            effect: r.get(4)?,
            seed: r.get(5)?,
            limit: r.get(6)?,
            requeue: r.get(7)?,
            filter_state: r.get(8)?,
            diff: (r.get(9)?, r.get(10)?),
            shuffle: r.get(11)?,
            pacing: r.get(12)?,
            countdown: r.get(13)?,
            fam_below: r.get(14)?,
            typed_sample: r
                .get::<_, Option<i64>>(15)?
                .and_then(|v| u8::try_from(v).ok()),
            cloze: r.get::<_, i64>(16)? != 0,
        })
    });
    match found {
        Ok(row) => Ok(Some(row)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(sql_err(e)),
    }
}

/// A run with its queue and full plan.
pub fn load_run(conn: &Connection, uid: Uid) -> Result<Option<Run>, StoreError> {
    let Some(row) = read_run_row(conn, uid)? else {
        return Ok(None);
    };
    let difficulty = match row.diff {
        (Some(min), Some(max)) => Some(DifficultyRange { min, max }),
        _ => None,
    };
    let filter = ItemFilter {
        kinds: load_kinds(conn, uid)?,
        stacks: load_stacks(conn, uid)?,
        tags_any: load_tags(conn, uid)?,
        state: state_filter_from_name(&row.filter_state)
            .ok_or_else(|| corrupt("filter_state", &row.filter_state))?,
        difficulty,
        familiarity_below: row.fam_below,
        cloze_only: row.cloze,
    };
    let plan = RunPlan {
        order: order_from_name(&row.order).ok_or_else(|| corrupt("order", &row.order))?,
        filter,
        effect: effect_from_name(&row.effect).ok_or_else(|| corrupt("effect", &row.effect))?,
        shuffle: row.shuffle,
        seed: row.seed as u64,
        limit: row.limit,
        requeue_again: row.requeue,
        pacing: pacing_from_parts(&row.pacing, row.countdown)
            .ok_or_else(|| corrupt("pacing", &row.pacing))?,
        typed_sample: row.typed_sample,
    };
    Ok(Some(Run {
        uid,
        mode: run_mode_from_name(&row.mode).ok_or_else(|| corrupt("mode", &row.mode))?,
        plan,
        queue: load_queue(conn, uid)?,
        state: run_state_from_name(&row.state).ok_or_else(|| corrupt("state", &row.state))?,
        started_at: row.started_at.map(UnixMs),
    }))
}
