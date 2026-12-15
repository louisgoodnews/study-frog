//! Inserting a run with its filter lists.

use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, params};
use studyfrog_core::pacing::{countdown_secs, pacing_name};
use studyfrog_core::plan::{
    ItemFilter, effect_name, item_kind_name, order_name, state_filter_name,
};
use studyfrog_core::run::{Run, run_mode_name, run_state_name};
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

/// Store a new run with its queue and the full plan, filter included.
pub fn insert_run(conn: &Connection, run: &Run) -> Result<(), StoreError> {
    let p = &run.plan;
    let range = p.filter.difficulty;
    if conn.prepare("SELECT typed_sample FROM run LIMIT 0").is_ok() {
        conn.execute(
            "INSERT INTO run (uid, mode, state, started_at_ms, order_name, effect, seed, run_limit, requeue_again,
                              filter_state, filter_diff_min, filter_diff_max, shuffle, pacing, countdown_secs, filter_fam_below, typed_sample, filter_cloze)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
            params![
                format_ulid(run.uid),
                run_mode_name(run.mode),
                run_state_name(run.state),
                run.started_at.map(|t| t.0),
                order_name(p.order),
                effect_name(p.effect),
                p.seed as i64,
                p.limit,
                p.requeue_again,
                state_filter_name(p.filter.state),
                range.map(|r| r.min),
                range.map(|r| r.max),
                p.shuffle,
                pacing_name(p.pacing),
                countdown_secs(p.pacing),
                p.filter.familiarity_below,
                p.typed_sample.map(|s| s as i64),
                p.filter.cloze_only,
            ],
        )
        .map_err(sql_err)?;
    } else {
        conn.execute(
            "INSERT INTO run (uid, mode, state, started_at_ms, order_name, effect, seed, run_limit, requeue_again,
                              filter_state, filter_diff_min, filter_diff_max, shuffle, pacing, countdown_secs, filter_fam_below)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                format_ulid(run.uid),
                run_mode_name(run.mode),
                run_state_name(run.state),
                run.started_at.map(|t| t.0),
                order_name(p.order),
                effect_name(p.effect),
                p.seed as i64,
                p.limit,
                p.requeue_again,
                state_filter_name(p.filter.state),
                range.map(|r| r.min),
                range.map(|r| r.max),
                p.shuffle,
                pacing_name(p.pacing),
                countdown_secs(p.pacing),
                p.filter.familiarity_below,
            ],
        )
        .map_err(sql_err)?;
    }
    insert_filter_lists(conn, run.uid, &p.filter)?;
    let mut stmt = conn
        .prepare_cached("INSERT INTO run_queue (run_uid, pos, item_uid) VALUES (?1, ?2, ?3)")
        .map_err(sql_err)?;
    for (pos, item) in run.queue.iter().enumerate() {
        stmt.execute(params![
            format_ulid(run.uid),
            pos as i64,
            format_ulid(*item)
        ])
        .map_err(sql_err)?;
    }
    Ok(())
}

/// Store a run's filter lists, one row per entry, in order.
fn insert_filter_lists(conn: &Connection, run: Uid, f: &ItemFilter) -> Result<(), StoreError> {
    let id = format_ulid(run);
    for (pos, kind) in f.kinds.iter().enumerate() {
        let sql = "INSERT INTO run_filter_kind (run_uid, pos, kind) VALUES (?1, ?2, ?3)";
        conn.execute(sql, params![id, pos as i64, item_kind_name(*kind)])
            .map_err(sql_err)?;
    }
    for (pos, stack) in f.stacks.iter().enumerate() {
        let sql = "INSERT INTO run_filter_stack (run_uid, pos, stack_uid) VALUES (?1, ?2, ?3)";
        conn.execute(sql, params![id, pos as i64, format_ulid(*stack)])
            .map_err(sql_err)?;
    }
    for (pos, tag) in f.tags_any.iter().enumerate() {
        let sql = "INSERT INTO run_filter_tag (run_uid, pos, tag) VALUES (?1, ?2, ?3)";
        conn.execute(sql, params![id, pos as i64, tag])
            .map_err(sql_err)?;
    }
    Ok(())
}
