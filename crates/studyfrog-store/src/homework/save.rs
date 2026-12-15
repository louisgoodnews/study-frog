//! Writing a homework item and deleting one.

use super::codes::priority_code;
use super::codes::status_code;
use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, params};
use studyfrog_calendar::homework::HomeworkItem;
use studyfrog_core::civil::format_date;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

/// Insert or replace a homework item with its checklist.
pub fn save_homework(conn: &Connection, item: &HomeworkItem) -> Result<(), StoreError> {
    let id = format_ulid(item.id);
    let course = item.course.map(format_ulid);
    let start = item.start.map(format_date);
    let tx = conn.unchecked_transaction().map_err(sql_err)?;
    tx.execute(
        "INSERT INTO homework_item (id, title, course, start_date, due_date, due_minute,
             estimate_min, priority, status, notes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(id) DO UPDATE SET title = ?2, course = ?3, start_date = ?4, due_date = ?5,
             due_minute = ?6, estimate_min = ?7, priority = ?8, status = ?9, notes = ?10",
        params![
            id,
            item.title,
            course,
            start,
            format_date(item.due.date),
            item.due.minute,
            item.estimate_min,
            priority_code(item.priority),
            status_code(item.status),
            item.notes,
        ],
    )
    .map_err(sql_err)?;
    tx.execute("DELETE FROM homework_step WHERE homework_id = ?1", [&id])
        .map_err(sql_err)?;
    for (position, step) in item.checklist.iter().enumerate() {
        tx.execute(
            "INSERT INTO homework_step (homework_id, position, text, done) VALUES (?1, ?2, ?3, ?4)",
            params![id, position as i64, step.text, i64::from(step.done)],
        )
        .map_err(sql_err)?;
    }
    tx.commit().map_err(sql_err)
}

/// Delete a homework item and its steps.
pub fn delete_homework(conn: &Connection, id: Uid) -> Result<bool, StoreError> {
    let id = format_ulid(id);
    let tx = conn.unchecked_transaction().map_err(sql_err)?;
    tx.execute("DELETE FROM homework_step WHERE homework_id = ?1", [&id])
        .map_err(sql_err)?;
    tx.execute("DELETE FROM homework_fired WHERE homework_id = ?1", [&id])
        .map_err(sql_err)?;
    let removed = tx
        .execute("DELETE FROM homework_item WHERE id = ?1", [&id])
        .map_err(sql_err)?;
    tx.commit().map_err(sql_err)?;
    Ok(removed > 0)
}
