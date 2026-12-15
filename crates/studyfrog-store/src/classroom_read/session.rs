//! Reading one classroom session with its parts.

use super::assignments::read_assignments;
use super::material::read_sources;
use super::material::read_turns;
use super::people::read_participants;
use crate::classroom_read_work::read_submissions;
use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, OptionalExtension};
use studyfrog_core::classroom::ClassroomSession;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

/// The session with this id, or `None` when no such session is stored.
pub(crate) fn read_session(
    conn: &Connection,
    id: Uid,
) -> Result<Option<ClassroomSession>, StoreError> {
    let key = format_ulid(id);
    let header: Option<(String, i64)> = conn
        .query_row(
            "SELECT title, created_at_ms FROM classroom_session WHERE uid = ?1",
            [&key],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(sql_err)?;
    let Some((title, created)) = header else {
        return Ok(None);
    };
    Ok(Some(ClassroomSession {
        id,
        title,
        created_at: UnixMs(created),
        participants: read_participants(conn, &key)?,
        turns: read_turns(conn, &key)?,
        assignments: read_assignments(conn, &key)?,
        submissions: read_submissions(conn, &key)?,
        sources: read_sources(conn, &key)?,
    }))
}
