//! Reading the stack rows of the overview: counts, settings and the tree of parent stacks.

use rusqlite::Connection;
use studyfrog_core::scheduler::scheduler_from_name;
use studyfrog_core::uid::Uid;
use studyfrog_md::names::decode_names;
use studyfrog_md::ulid::parse_ulid;

use crate::error::{StoreError, sql_err};
use crate::overview::StackRow;

/// The query that lists every stack with its folder, item counts, settings and item fields.
const STACKS_SQL: &str = "
SELECT s.uid, i.title, s.folder, s.scheduler, s.daily_new_limit, s.daily_review_limit,
       (SELECT COUNT(*) FROM item x WHERE x.stack_path = s.folder AND x.kind = 'note'),
       (SELECT COUNT(*) FROM item x WHERE x.stack_path = s.folder AND x.kind = 'card'),
       (SELECT COUNT(*) FROM item x WHERE x.stack_path = s.folder AND x.kind = 'question'),
       i.subjects, i.status, i.key, s.presentation,
       (SELECT c.format_comparison FROM stack_config c WHERE c.folder = s.folder)
FROM stack_setting s JOIN item i ON i.uid = s.uid
ORDER BY s.folder";

/// Reads one stack row of a [STACKS_SQL] result; the uid and parent are filled in later.
fn stack_row(r: &rusqlite::Row) -> rusqlite::Result<(String, StackRow)> {
    let scheduler: Option<String> = r.get(3)?;
    let count = |i| r.get::<_, i64>(i).map(|n| n as usize);
    let row = StackRow {
        uid: Uid(0),
        title: r.get(1)?,
        folder: r.get(2)?,
        parent: None,
        subjects: subjects_of(r.get::<_, Option<String>>(9)?),
        notes: count(6)?,
        cards: count(7)?,
        questions: count(8)?,
        scheduler: scheduler.as_deref().and_then(scheduler_from_name),
        daily_new_limit: r.get(4)?,
        daily_review_limit: r.get(5)?,
        status: r
            .get::<_, Option<String>>(10)?
            .as_deref()
            .and_then(studyfrog_core::status::status_from_name),
        key: r.get(11)?,
        presentation: r
            .get::<_, Option<String>>(12)?
            .as_deref()
            .and_then(studyfrog_core::presentation::presentation_from_name),
        format_comparison: r.get::<_, Option<i64>>(13)?.is_some_and(|v| v != 0),
    };
    Ok((r.get(0)?, row))
}

/// The names in the stored `subjects` value (plain or quoted, see `studyfrog_md::names`).
fn subjects_of(list: Option<String>) -> Vec<String> {
    list.as_deref().map_or_else(Vec::new, decode_names)
}

/// Every stack in tree order, with its parent set.
pub(crate) fn stacks(conn: &Connection) -> Result<Vec<StackRow>, StoreError> {
    let mut stmt = conn.prepare(STACKS_SQL).map_err(sql_err)?;
    let rows = stmt.query_map([], stack_row).map_err(sql_err)?;
    let mut out = Vec::new();
    for row in rows {
        let (id, mut stack) = row.map_err(sql_err)?;
        stack.uid = parse_ulid(&id).ok_or_else(|| StoreError::Corrupt(format!("ulid: {id:?}")))?;
        out.push(stack);
    }
    set_parents(&mut out);
    out.sort_by(|a, b| a.folder.split('/').cmp(b.folder.split('/')));
    Ok(out)
}

/// Each stack's parent is the stack with the longest folder that contains it.
fn set_parents(stacks: &mut [StackRow]) {
    let folders: Vec<String> = stacks.iter().map(|s| s.folder.clone()).collect();
    for s in stacks.iter_mut() {
        s.parent = folders
            .iter()
            .filter(|f| **f != s.folder && (f.is_empty() || s.folder.starts_with(&format!("{f}/"))))
            .max_by_key(|f| f.len())
            .cloned();
    }
}
