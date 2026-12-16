//! Resolves each kind of export target into its ordered item UIDs and metadata.

use std::collections::HashSet;

use rusqlite::params;
use studyfrog_md::ulid::format_ulid;

use crate::pdf_export_types::{ExportTarget, PdfExportError};
use crate::session::VaultSession;

use super::sql::err_sql;
use super::stack::{collect_stack_uids, stack_info};
use super::target::TargetScope;

/// Resolve any [`ExportTarget`] into its complete ordered items and metadata.
pub fn resolve_target_scope(
    session: &VaultSession,
    target: &ExportTarget,
) -> Result<TargetScope, PdfExportError> {
    match target {
        ExportTarget::SingleItem(uid) => {
            let sql = "SELECT title FROM item WHERE uid = ?1";
            let mut stmt = session.conn.prepare(sql).map_err(err_sql)?;
            let id_str = format_ulid(*uid);
            let mut rows = stmt.query(params![id_str]).map_err(err_sql)?;
            if let Some(row) = rows.next().map_err(err_sql)? {
                let title: String = row.get(0).map_err(err_sql)?;
                Ok(TargetScope {
                    title,
                    description: None,
                    uids: vec![*uid],
                })
            } else {
                Err(PdfExportError::NotFound(format!("item {id_str}")))
            }
        }
        ExportTarget::Selection(uids) => {
            let mut seen = HashSet::new();
            let mut deduped = Vec::new();
            for uid in uids {
                if seen.insert(*uid) {
                    let sql = "SELECT 1 FROM item WHERE uid = ?1";
                    let mut stmt = session.conn.prepare(sql).map_err(err_sql)?;
                    let id_str = format_ulid(*uid);
                    if stmt.exists(params![id_str]).map_err(err_sql)? {
                        deduped.push(*uid);
                    }
                }
            }
            if deduped.is_empty() {
                return Err(PdfExportError::EmptyExport);
            }
            let title = if deduped.len() == 1 {
                let sql = "SELECT title FROM item WHERE uid = ?1";
                let mut stmt = session.conn.prepare(sql).map_err(err_sql)?;
                let id_str = format_ulid(deduped[0]);
                stmt.query_row(params![id_str], |r| r.get(0))
                    .unwrap_or_else(|_| "Selection".to_string())
            } else {
                "Selected Notes".to_string()
            };
            Ok(TargetScope {
                title,
                description: None,
                uids: deduped,
            })
        }
        ExportTarget::Stack(folder) => {
            let (title, description) = stack_info(session, folder)?;
            let uids = collect_stack_uids(session, folder)?;
            if uids.is_empty() {
                return Err(PdfExportError::EmptyExport);
            }
            Ok(TargetScope {
                title,
                description,
                uids,
            })
        }
    }
}
