//! Reading homework items back, with their checklist steps.

use super::codes::corrupt;
use super::codes::priority_from_code;
use super::codes::status_from_code;
use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, Row};
use std::collections::HashMap;
use studyfrog_calendar::homework::{ChecklistItem, HomeworkItem};
use studyfrog_core::civil::{Date, LocalTime, parse_date};
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::{format_ulid, parse_ulid};

/// One `homework` row as read from SQLite, before its codes and dates are decoded.
type RawItem = (
    String,
    String,
    Option<String>,
    Option<String>,
    String,
    u16,
    u32,
    String,
    String,
    String,
);

/// Read one `homework` row into a [`RawItem`].
fn row_to_raw(r: &Row) -> rusqlite::Result<RawItem> {
    Ok((
        r.get(0)?,
        r.get(1)?,
        r.get(2)?,
        r.get(3)?,
        r.get(4)?,
        r.get(5)?,
        r.get(6)?,
        r.get(7)?,
        r.get(8)?,
        r.get(9)?,
    ))
}

/// Parse a stored `YYYY-MM-DD` day, or report a corrupt value.
fn parse_day(text: &str) -> Result<Date, StoreError> {
    parse_date(text).ok_or_else(|| corrupt("date", text))
}

/// Load all homework items ordered by due date and time, with their checklists.
pub fn load_homework(conn: &Connection) -> Result<Vec<HomeworkItem>, StoreError> {
    let sql = "SELECT id, title, course, start_date, due_date, due_minute, estimate_min,
                      priority, status, notes
               FROM homework_item ORDER BY due_date, due_minute, id";
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let raw = stmt
        .query_map([], row_to_raw)
        .map_err(sql_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sql_err)?;
    let steps = load_steps(conn)?;
    let mut items = Vec::with_capacity(raw.len());
    for (id, title, course, start, due_date, due_minute, estimate_min, priority, status, notes) in
        raw
    {
        let uid = parse_ulid(&id).ok_or_else(|| corrupt("ulid", &id))?;
        let course = course
            .as_deref()
            .map(|s| parse_ulid(s).ok_or_else(|| corrupt("ulid", s)))
            .transpose()?;
        let start = start.as_deref().map(parse_day).transpose()?;
        items.push(HomeworkItem {
            id: uid,
            title,
            course,
            start,
            due: LocalTime {
                date: parse_day(&due_date)?,
                minute: due_minute,
            },
            estimate_min,
            priority: priority_from_code(&priority)?,
            status: status_from_code(&status)?,
            checklist: steps.get(&id).cloned().unwrap_or_default(),
            notes,
        });
    }
    Ok(items)
}

/// The checklist steps of every homework item, keyed by its id, in position order.
fn load_steps(conn: &Connection) -> Result<HashMap<String, Vec<ChecklistItem>>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT homework_id, text, done FROM homework_step ORDER BY homework_id, position")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })
        .map_err(sql_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sql_err)?;
    let mut map: HashMap<String, Vec<ChecklistItem>> = HashMap::new();
    for (id, text, done) in rows {
        map.entry(id).or_default().push(ChecklistItem {
            text,
            done: done != 0,
        });
    }
    Ok(map)
}

/// Load one homework item by id, if it exists.
pub fn load_homework_item(conn: &Connection, id: Uid) -> Result<Option<HomeworkItem>, StoreError> {
    let wanted = format_ulid(id);
    Ok(load_homework(conn)?
        .into_iter()
        .find(|item| format_ulid(item.id) == wanted))
}
