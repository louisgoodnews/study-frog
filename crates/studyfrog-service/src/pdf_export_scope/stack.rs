//! Stack lookups: the stack's title and description, and the UIDs of the items it holds.

use std::collections::HashSet;

use rusqlite::params;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::parse_ulid;

use crate::pdf_export_types::PdfExportError;
use crate::session::VaultSession;

use super::sql::err_sql;

/// Returns the title and description of a stack folder, or the vault name for the root.
pub(super) fn stack_info(
    session: &VaultSession,
    folder: &str,
) -> Result<(String, Option<String>), PdfExportError> {
    if folder.is_empty() {
        let root_name = session
            .root
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Vault");
        return Ok((format!("{root_name} Export"), None));
    }
    let sql = "SELECT title, COALESCE(body, '') FROM item WHERE kind = 'stack' AND stack_path = ?1";
    let mut stmt = session.conn.prepare(sql).map_err(err_sql)?;
    let mut rows = stmt.query(params![folder]).map_err(err_sql)?;
    if let Some(row) = rows.next().map_err(err_sql)? {
        let title: String = row.get(0).map_err(err_sql)?;
        let body: String = row.get(1).map_err(err_sql)?;
        let desc = if body.trim().is_empty() {
            None
        } else {
            Some(body.trim().to_string())
        };
        Ok((title, desc))
    } else {
        let title = folder.rsplit('/').next().unwrap_or(folder);
        Ok((title.to_string(), None))
    }
}

/// Collects the UIDs of the items in a stack folder: primary members first, then references, without repeats.
pub(super) fn collect_stack_uids(
    session: &VaultSession,
    folder: &str,
) -> Result<Vec<Uid>, PdfExportError> {
    let (primary_sql, is_root) = if folder.is_empty() {
        (
            "SELECT uid, path FROM item WHERE kind <> 'stack' ORDER BY path, uid",
            true,
        )
    } else {
        (
            "SELECT uid, path FROM item WHERE kind <> 'stack' AND (stack_path = ?1 OR stack_path LIKE ?2) ORDER BY path, uid",
            false,
        )
    };

    let mut primary_uids = Vec::new();
    let prefix = format!("{folder}/%");
    let mut stmt = session.conn.prepare(primary_sql).map_err(err_sql)?;
    let mut rows = if is_root {
        stmt.query([]).map_err(err_sql)?
    } else {
        stmt.query(params![folder, prefix]).map_err(err_sql)?
    };

    while let Some(row) = rows.next().map_err(err_sql)? {
        let id_str: String = row.get(0).map_err(err_sql)?;
        if let Some(uid) = parse_ulid(&id_str) {
            primary_uids.push(uid);
        }
    }

    let mut referenced_uids = Vec::new();
    let ref_sql = if is_root {
        "SELECT DISTINCT m.item_uid, i.path FROM membership m JOIN item i ON i.uid = m.item_uid WHERE m.is_primary = 0 ORDER BY i.path, m.item_uid"
    } else {
        "SELECT DISTINCT m.item_uid, i.path FROM membership m JOIN item i ON i.uid = m.item_uid
         WHERE m.is_primary = 0 AND m.stack_uid IN (
             SELECT uid FROM stack_identity WHERE folder = ?1 OR folder LIKE ?2
         ) ORDER BY i.path, m.item_uid"
    };

    let mut ref_stmt = session.conn.prepare(ref_sql).map_err(err_sql)?;
    let mut ref_rows = if is_root {
        ref_stmt.query([]).map_err(err_sql)?
    } else {
        ref_stmt.query(params![folder, prefix]).map_err(err_sql)?
    };

    while let Some(row) = ref_rows.next().map_err(err_sql)? {
        let id_str: String = row.get(0).map_err(err_sql)?;
        if let Some(uid) = parse_ulid(&id_str) {
            referenced_uids.push(uid);
        }
    }

    let mut seen = HashSet::new();
    let mut combined = Vec::new();
    for uid in primary_uids.into_iter().chain(referenced_uids) {
        if seen.insert(uid) {
            combined.push(uid);
        }
    }

    Ok(combined)
}
