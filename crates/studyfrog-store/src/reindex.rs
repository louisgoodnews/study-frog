//! Incremental reconciliation of the vault with the index.
//!
//! Cost model: unchanged files (same size and mtime) are only stat-ed, touched-but-identical files
//! are read and hashed but not parsed, everything else is parsed. One transaction applies it all.

mod apply;
mod ids;
mod process;
mod report;

pub use report::ReindexReport;

use crate::error::{StoreError, sql_err};
use crate::index::load_rows;
use crate::stackcfg::{list_stack_configs, sync_stack_configs};
use crate::stackmap::stack_folders;
use crate::vault::{VaultFile, list_markdown};
use apply::apply;
use ids::clashes;
use ids::live_ids;
use process::Processed;
use process::needs_read;
use process::process;
use rusqlite::Connection;
use std::path::Path;

/// Bring the index in line with the vault.
pub fn reindex(conn: &mut Connection, root: &Path) -> Result<ReindexReport, StoreError> {
    reindex_files(conn, root, &list_markdown(root)?)
}

/// Like [`reindex`] for a vault listing the caller already has (see `poll`).
pub fn reindex_files(
    conn: &mut Connection,
    root: &Path,
    listed: &[VaultFile],
) -> Result<ReindexReport, StoreError> {
    let rows = load_rows(conn)?;
    let folders = stack_folders(listed);
    let processed: Vec<Processed> = listed
        .iter()
        .filter(|f| needs_read(f, rows.get(&f.rel)))
        .map(|f| process(f, rows.get(&f.rel), &folders))
        .collect();
    let clash = clashes(&live_ids(listed, &rows, &processed));
    let mut report = apply(conn, listed, &rows, processed, &clash, &folders)?;
    let tx = conn.transaction().map_err(sql_err)?;
    let sync = sync_stack_configs(&tx, &list_stack_configs(root, &folders))?;
    tx.commit().map_err(sql_err)?;
    (report.configs_updated, report.configs_invalid) = (sync.updated, sync.invalid);
    Ok(report)
}
