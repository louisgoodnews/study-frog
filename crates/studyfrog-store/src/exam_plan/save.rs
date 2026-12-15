//! Writing an exam plan and deleting one.

use super::codec::encode_window;
use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, params};
use studyfrog_calendar::exam_plan::{ExamPlan, ExamTarget};
use studyfrog_core::civil::format_date;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

/// Insert or replace an `ExamPlan`, its targets, and its schedule blocks atomically.
pub fn save_exam_plan(conn: &mut Connection, plan: &ExamPlan) -> Result<(), StoreError> {
    let tx = conn.transaction().map_err(sql_err)?;
    let id_str = format_ulid(plan.id);
    let (mode, weeks, reasons_json) = encode_window(&plan.window);
    tx.execute(
        "INSERT INTO exam_plan (id, title, exam_date, window_mode, window_weeks, reasons_json, created_ms, updated_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(id) DO UPDATE SET title = ?2, exam_date = ?3, window_mode = ?4, window_weeks = ?5,
             reasons_json = ?6, updated_ms = ?8",
        params![
            id_str,
            plan.title,
            format_date(plan.exam_date),
            mode,
            weeks,
            reasons_json,
            plan.created_ms,
            plan.updated_ms,
        ],
    )
    .map_err(sql_err)?;

    tx.execute("DELETE FROM exam_target WHERE plan_id = ?1", [&id_str])
        .map_err(sql_err)?;
    for (pos, target) in plan.targets.iter().enumerate() {
        let (kind, val) = match target {
            ExamTarget::Stack(folder) => ("stack", folder.clone()),
            ExamTarget::Item(uid) => ("item", format_ulid(*uid)),
        };
        tx.execute(
            "INSERT INTO exam_target (plan_id, pos, kind, target_value) VALUES (?1, ?2, ?3, ?4)",
            params![id_str, pos as i64, kind, val],
        )
        .map_err(sql_err)?;
    }

    tx.execute(
        "DELETE FROM exam_schedule_block WHERE plan_id = ?1",
        [&id_str],
    )
    .map_err(sql_err)?;
    for block in &plan.blocks {
        let uids: Vec<String> = block.item_uids.iter().map(|u| format_ulid(*u)).collect();
        let uids_json = serde_json::to_string(&uids).unwrap_or_else(|_| "[]".to_owned());
        tx.execute(
            "INSERT INTO exam_schedule_block (plan_id, block_date, item_uids_json, new_count, review_count)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                id_str,
                format_date(block.date),
                uids_json,
                block.new_count as i64,
                block.review_count as i64,
            ],
        )
        .map_err(sql_err)?;
    }
    tx.commit().map_err(sql_err)
}

/// Delete an `ExamPlan` and cascade-delete its targets and blocks.
pub fn delete_exam_plan(conn: &Connection, id: Uid) -> Result<bool, StoreError> {
    conn.execute("DELETE FROM exam_plan WHERE id = ?1", [format_ulid(id)])
        .map(|n| n > 0)
        .map_err(sql_err)
}
