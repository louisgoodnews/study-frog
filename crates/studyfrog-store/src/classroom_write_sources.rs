//! Writes the sources a classroom session draws on, one row per source in order.

use rusqlite::{Connection, params};
use studyfrog_core::classroom::{SourceKind, SourceRef};
use studyfrog_md::ulid::format_ulid;

use crate::classroom_write::db_int;
use crate::error::{StoreError, sql_err};
/// The sources a session draws on, in their order.
pub(crate) fn write_sources(
    conn: &Connection,
    uid: &str,
    sources: &[SourceRef],
) -> Result<(), StoreError> {
    for (idx, source) in sources.iter().enumerate() {
        conn.execute(
            "INSERT INTO classroom_source (session_uid, idx, kind, item_uid) VALUES (?1, ?2, ?3, ?4)",
            params![uid, db_int(idx), source_kind_name(source.kind), format_ulid(source.uid)],
        )
        .map_err(sql_err)?;
    }
    Ok(())
}

/// The name a source kind is stored under.
fn source_kind_name(kind: SourceKind) -> &'static str {
    match kind {
        SourceKind::Stack => "stack",
        SourceKind::Note => "note",
        SourceKind::Pdf => "pdf",
    }
}
