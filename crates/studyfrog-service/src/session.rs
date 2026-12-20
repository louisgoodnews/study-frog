//! An open vault: opening it (index, migrate, reindex) and keeping it current by polling.

use std::path::{Path, PathBuf};

use crate::pdfs::index_pdfs;
use rusqlite::Connection;
use studyfrog_core::settings::{VaultSettings, vault_settings_default};
use studyfrog_store::db::open_db;
use studyfrog_store::error::StoreError;
use studyfrog_store::migrate::migrate;
use studyfrog_store::overview::{VaultOverview, load_overview};
use studyfrog_store::poll::{PollOutcome, PollState, poll_changes, prime};
use studyfrog_store::reindex::reindex;
use studyfrog_store::runs::abort_unfinished_runs;
use studyfrog_store::schema::MIGRATIONS;
use studyfrog_store::vault_config::read_vault_settings;

pub use self::error::{ServiceError, describe_service_error};

mod error;

/// Files modified more recently than this are left for the next poll (half-written files).
pub const SETTLE_NS: i64 = 200_000_000;
/// Where the index lives inside a vault (hidden, so it is never scanned as content).
const INDEX_DIR: &str = ".studyfrog";
/// The file name of the search index inside a vault's index folder.
const INDEX_FILE: &str = "index.sqlite";

/// An open vault and its index connection.
pub struct VaultSession {
    /// Vault folder.
    pub root: PathBuf,
    /// Connection to the vault's index.
    pub conn: Connection,
    /// Change-detection state.
    pub poll: PollState,
    /// PDF files waiting for their text to be extracted.
    pub pdf_pending: usize,
}

/// What a front end shows about an open vault.
#[derive(Debug, Clone, PartialEq)]
pub struct VaultInfo {
    /// Absolute path of the vault folder.
    pub root: String,
    /// Folder name, used as the title.
    pub name: String,
    /// Stacks, inbox count and problems.
    pub overview: VaultOverview,
    /// Settings from `studyfrog.toml` (defaults when absent or invalid).
    pub settings: VaultSettings,
    /// Why `studyfrog.toml` was not used, if it was invalid.
    pub settings_error: Option<String>,
}

/// Wraps a store error as a service error.
fn store(e: StoreError) -> ServiceError {
    ServiceError::Store(e)
}

/// Overview and effective settings of the vault, read from the index and `studyfrog.toml`.
pub fn vault_info(root: &Path, conn: &Connection) -> Result<VaultInfo, ServiceError> {
    let overview = load_overview(conn).map_err(store)?;
    let (settings, settings_error) = match read_vault_settings(root) {
        Ok(s) => (s, None),
        Err(e) => (vault_settings_default(), Some(e.to_string())),
    };
    let name = root.file_name().map_or_else(
        || root.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    Ok(VaultInfo {
        root: root.display().to_string(),
        name,
        overview,
        settings,
        settings_error,
    })
}

/// Open a vault folder: create its index if needed, bring the index up to date, and describe it.
pub fn open_vault(path: &str) -> Result<(VaultSession, VaultInfo), ServiceError> {
    let root = PathBuf::from(path);
    if !root.is_dir() {
        return Err(ServiceError::NotAFolder(path.to_owned()));
    }
    let dir = root.join(INDEX_DIR);
    std::fs::create_dir_all(&dir)
        .map_err(|e| ServiceError::Io(format!("cannot create {}: {e}", dir.display())))?;
    let mut conn = open_db(&dir.join(INDEX_FILE)).map_err(store)?;
    migrate(&mut conn, MIGRATIONS).map_err(store)?;
    // Start-up check: trash entries that have reached their 30 days are deleted for good (STORY-0327).
    let _ = crate::trash_expiry::expire_due(&root, crate::trash::now_ms());
    crate::content::repair_imported_cards(&conn, &root);
    // Fingerprint first: a file that changes while indexing still shows up at the next poll.
    let poll = prime(&root).map_err(store)?;
    reindex(&mut conn, &root).map_err(store)?;
    abort_unfinished_runs(&mut conn).map_err(store)?;
    let info = vault_info(&root, &conn)?;
    Ok((
        VaultSession {
            root,
            conn,
            poll,
            pdf_pending: 0,
        },
        info,
    ))
}

/// Check the vault for changes. `Some(info)` when something was reindexed, `None` otherwise.
pub fn poll_vault(
    session: &mut VaultSession,
    now_ns: i64,
) -> Result<Option<VaultInfo>, ServiceError> {
    let (state, outcome) = poll_changes(
        &mut session.conn,
        &session.root,
        session.poll,
        now_ns,
        SETTLE_NS,
    )
    .map_err(store)?;
    session.poll = state;
    let pdfs_changed = index_pdfs(session, now_ns)?;
    match outcome {
        PollOutcome::Reindexed(_) => vault_info(&session.root, &session.conn).map(Some),
        _ if pdfs_changed => vault_info(&session.root, &session.conn).map(Some),
        PollOutcome::Unchanged | PollOutcome::Settling => Ok(None),
    }
}

/// The vault's current `studyfrog.toml` settings, or the defaults when it is absent or invalid
/// (an invalid file is reported by [`vault_info`]).
pub fn current_settings(session: &VaultSession) -> VaultSettings {
    read_vault_settings(&session.root).unwrap_or_else(|_| vault_settings_default())
}
