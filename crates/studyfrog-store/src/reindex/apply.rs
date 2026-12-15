//! Writing one reindex to the database in one transaction.

use super::process::Processed;
use super::process::path_of;
use super::report::ReindexReport;
use crate::error::{StoreError, sql_err};
use crate::index::{FileRow, delete_files, demote_file, restack_item, touch_file, write_scanned};
use crate::scan::duplicate_error;
use crate::stackmap::owning_stack;
use crate::vault::VaultFile;
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};

/// Write the reindex to the database in one transaction, and count what changed.
pub(super) fn apply(
    conn: &mut Connection,
    listed: &[VaultFile],
    rows: &HashMap<String, FileRow>,
    processed: Vec<Processed>,
    clash: &HashMap<String, String>,
    folders: &HashSet<String>,
) -> Result<ReindexReport, StoreError> {
    let present: HashSet<&str> = listed.iter().map(|f| f.rel.as_str()).collect();
    let gone: Vec<String> = rows
        .keys()
        .filter(|p| !present.contains(p.as_str()))
        .cloned()
        .collect();
    let reread: HashSet<String> = processed.iter().map(|p| path_of(p).to_owned()).collect();
    let mut report = ReindexReport {
        files: listed.len(),
        removed: gone.len(),
        ..Default::default()
    };
    report.unchanged = listed.len() - reread.len();
    let tx = conn.transaction().map_err(sql_err)?;
    delete_files(&tx, &gone)?;
    for p in processed {
        match p {
            Processed::Touched(f) if !clash.contains_key(&f.rel) => {
                touch_file(&tx, &f.rel, f.size, f.mtime_ns)?;
                report.touched += 1;
            }
            Processed::Touched(f) => demote_file(&tx, &f.rel, &clash[&f.rel])?,
            Processed::Parsed(mut s) => {
                if let Some(reason) = clash.get(&s.file.rel) {
                    s.outcome = Err(duplicate_error(reason.clone()));
                }
                write_scanned(&tx, &s)?;
                if s.outcome.is_ok() {
                    report.indexed += 1
                } else {
                    report.failed += 1
                }
            }
        }
    }
    report.failed += demote_unread(&tx, listed, rows, &reread, clash)?;
    report.restacked = restack(&tx, listed, rows, &reread, folders)?;
    tx.commit().map_err(sql_err)?;
    Ok(report)
}

/// Previously indexed files that were not re-read but now clash with another file.
fn demote_unread(
    tx: &rusqlite::Transaction,
    listed: &[VaultFile],
    rows: &HashMap<String, FileRow>,
    reread: &HashSet<String>,
    clash: &HashMap<String, String>,
) -> Result<usize, StoreError> {
    let mut count = 0;
    for f in listed.iter().filter(|f| !reread.contains(&f.rel)) {
        let indexed = rows.get(&f.rel).is_some_and(|r| r.uid.is_some());
        if let (true, Some(reason)) = (indexed, clash.get(&f.rel)) {
            demote_file(tx, &f.rel, reason)?;
            count += 1;
        }
    }
    Ok(count)
}

/// Unread, still-indexed files whose owning stack folder changed.
fn restack(
    tx: &rusqlite::Transaction,
    listed: &[VaultFile],
    rows: &HashMap<String, FileRow>,
    reread: &HashSet<String>,
    folders: &HashSet<String>,
) -> Result<usize, StoreError> {
    let mut count = 0;
    for f in listed.iter().filter(|f| !reread.contains(&f.rel)) {
        let Some(row) = rows.get(&f.rel).filter(|r| r.uid.is_some()) else {
            continue;
        };
        let now = owning_stack(&f.rel, folders);
        if now != row.stack {
            restack_item(tx, &f.rel, now.as_deref())?;
            count += 1;
        }
    }
    Ok(count)
}
