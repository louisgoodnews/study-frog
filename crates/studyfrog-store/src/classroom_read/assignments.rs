//! Assignments of a classroom session, with their rubric and kind.

use super::people::read_groups;
use super::rows::index_of;
use super::rows::query_all;
use crate::error::StoreError;
use crate::runs::{corrupt, uid_of};
use rusqlite::{Connection, params};
use studyfrog_core::classroom::{Assignment, AssignmentKind};

/// Every assignment of a classroom session, in stored order.
pub(super) fn read_assignments(
    conn: &Connection,
    key: &str,
) -> Result<Vec<Assignment>, StoreError> {
    let rows = query_all(
        conn,
        "SELECT uid, title, prompt, kind, assignee FROM classroom_assignment
         WHERE session_uid = ?1 ORDER BY seq",
        [key],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<i64>>(4)?,
            ))
        },
    )?;
    rows.into_iter()
        .map(|(uid, title, prompt, kind, assignee)| {
            let kind = assignment_kind(conn, key, &uid, &kind, assignee)?;
            let rubric = read_rubric(conn, key, &uid)?;
            Ok(Assignment {
                id: uid_of(&uid)?,
                title,
                prompt,
                rubric,
                kind,
            })
        })
        .collect()
}

/// The grading points of one assignment, in order.
fn read_rubric(conn: &Connection, key: &str, assignment: &str) -> Result<Vec<String>, StoreError> {
    query_all(
        conn,
        "SELECT text FROM classroom_rubric WHERE session_uid = ?1 AND assignment_uid = ?2 ORDER BY idx",
        params![key, assignment],
        |r| r.get(0),
    )
}

/// The kind of one assignment, from its stored text, its assignee and its groups.
fn assignment_kind(
    conn: &Connection,
    key: &str,
    uid: &str,
    kind: &str,
    assignee: Option<i64>,
) -> Result<AssignmentKind, StoreError> {
    match (kind, assignee) {
        ("solo", Some(a)) => Ok(AssignmentKind::Solo {
            assignee: index_of(a)?,
        }),
        ("group", None) => Ok(AssignmentKind::Group {
            groups: read_groups(conn, key, uid)?,
        }),
        _ => Err(corrupt("assignment kind", kind)),
    }
}
