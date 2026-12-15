//! Participants, groups and group members of a classroom session.

use super::rows::index_of;
use super::rows::query_all;
use crate::error::StoreError;
use crate::runs::corrupt;
use rusqlite::{Connection, params};
use studyfrog_core::classroom::{GroupRoster, Participant};

/// One participant from its stored kind and name.
fn participant_of(kind: &str, name: String) -> Result<Participant, StoreError> {
    match kind {
        "teacher" => Ok(Participant::Teacher { name }),
        "simulated_student" => Ok(Participant::SimulatedStudent { name }),
        "user" => Ok(Participant::User { name }),
        other => Err(corrupt("participant kind", other)),
    }
}

/// Every participant of a classroom session, in stored order.
pub(super) fn read_participants(
    conn: &Connection,
    key: &str,
) -> Result<Vec<Participant>, StoreError> {
    let rows = query_all(
        conn,
        "SELECT kind, name FROM classroom_participant WHERE session_uid = ?1 ORDER BY idx",
        [key],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
    )?;
    rows.into_iter()
        .map(|(kind, name)| participant_of(&kind, name))
        .collect()
}

/// Every group roster of one assignment.
pub(super) fn read_groups(
    conn: &Connection,
    key: &str,
    assignment: &str,
) -> Result<Vec<GroupRoster>, StoreError> {
    let rows = query_all(
        conn,
        "SELECT idx, name FROM classroom_group WHERE session_uid = ?1 AND assignment_uid = ?2 ORDER BY idx",
        params![key, assignment],
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
    )?;
    rows.into_iter()
        .map(|(idx, name)| {
            Ok(GroupRoster {
                name,
                members: read_members(conn, key, assignment, idx)?,
            })
        })
        .collect()
}

/// The members of one group of an assignment.
fn read_members(
    conn: &Connection,
    key: &str,
    assignment: &str,
    group: i64,
) -> Result<Vec<usize>, StoreError> {
    let rows = query_all(
        conn,
        "SELECT participant FROM classroom_group_member
         WHERE session_uid = ?1 AND assignment_uid = ?2 AND group_idx = ?3 ORDER BY seq",
        params![key, assignment, group],
        |r| r.get::<_, i64>(0),
    )?;
    rows.into_iter().map(index_of).collect()
}
