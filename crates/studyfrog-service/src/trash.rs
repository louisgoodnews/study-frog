//! The vault trash: deleted items wait in `.trash/` for 30 days, where they can be restored or emptied. Each
//! trash entry is one folder under `.trash/` holding a manifest and the moved files or folders.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use studyfrog_store::poll::prime;
use studyfrog_store::reindex::reindex;

use crate::session::{ServiceError, VaultSession};

/// The folder in a vault that holds deleted items.
pub const TRASH_DIR: &str = ".trash";
/// How long a deleted entry stays in the trash, in milliseconds (30 days).
pub const EXPIRY_MS: u64 = 30 * 86_400_000;
/// The name of the manifest file inside a trash entry.
pub const MANIFEST: &str = "trash.txt";

/// One file or folder that was moved into the trash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrashPart {
    /// Vault-relative path the part had before it was deleted.
    pub original: String,
    /// Whether the part is a folder (a stack, with its items) rather than one file.
    pub is_folder: bool,
}

/// One deletion: the parts that were removed together, and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrashEntry {
    /// The entry's folder name inside `.trash/`.
    pub id: String,
    /// When the deletion happened, in milliseconds since the Unix epoch.
    pub deleted_ms: u64,
    /// The parts, in the order they were deleted; their payloads are `p0`, `p1`, and so on.
    pub parts: Vec<TrashPart>,
}

/// The current time in milliseconds since the Unix epoch.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Whole days left before an entry deleted at `deleted_ms` expires, counted at `now`. Zero when expired.
pub fn days_left(deleted_ms: u64, now: u64) -> u64 {
    let expires = deleted_ms.saturating_add(EXPIRY_MS);
    expires.saturating_sub(now).div_ceil(86_400_000)
}

/// Whether an entry deleted at `deleted_ms` has reached its 30 days by `now`.
pub fn is_expired(deleted_ms: u64, now: u64) -> bool {
    now.saturating_sub(deleted_ms) >= EXPIRY_MS
}

/// The trash folder of a vault root.
pub fn trash_root(root: &Path) -> std::path::PathBuf {
    root.join(TRASH_DIR)
}

/// Re-reads the index and the poll state after items moved in or out of the vault.
pub fn refresh_index(session: &mut VaultSession) -> Result<(), ServiceError> {
    reindex(&mut session.conn, &session.root).map_err(ServiceError::Store)?;
    session.poll = prime(&session.root).map_err(ServiceError::Store)?;
    Ok(())
}
