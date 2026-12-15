//! Sources and chat turns of a classroom session.

use super::rows::index_of;
use super::rows::query_all;
use crate::error::StoreError;
use crate::runs::{corrupt, uid_of};
use rusqlite::Connection;
use studyfrog_core::classroom::{ChatTurn, SourceKind, SourceRef};
use studyfrog_core::time::UnixMs;

/// One source reference from its stored kind and item key.
fn source_of(kind: &str, item: &str) -> Result<SourceRef, StoreError> {
    let kind = match kind {
        "stack" => SourceKind::Stack,
        "note" => SourceKind::Note,
        "pdf" => SourceKind::Pdf,
        other => return Err(corrupt("source kind", other)),
    };
    Ok(SourceRef {
        kind,
        uid: uid_of(item)?,
    })
}

/// Every source of a classroom session, in stored order.
pub(super) fn read_sources(conn: &Connection, key: &str) -> Result<Vec<SourceRef>, StoreError> {
    let rows = query_all(
        conn,
        "SELECT kind, item_uid FROM classroom_source WHERE session_uid = ?1 ORDER BY idx",
        [key],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
    )?;
    rows.into_iter()
        .map(|(kind, item)| source_of(&kind, &item))
        .collect()
}

/// Every chat turn of a classroom session, in order.
pub(super) fn read_turns(conn: &Connection, key: &str) -> Result<Vec<ChatTurn>, StoreError> {
    let rows = query_all(
        conn,
        "SELECT seq, speaker, at_ms, text FROM classroom_turn WHERE session_uid = ?1 ORDER BY seq",
        [key],
        |r| {
            Ok((
                r.get::<_, u32>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
            ))
        },
    )?;
    rows.into_iter()
        .map(|(seq, speaker, at, text)| {
            Ok(ChatTurn {
                seq,
                speaker: index_of(speaker)?,
                at: UnixMs(at),
                text,
            })
        })
        .collect()
}
