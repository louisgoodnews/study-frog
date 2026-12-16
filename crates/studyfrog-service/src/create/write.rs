//! Writing new files, and bringing the index up to date after a write.

use std::fs;
use std::path::Path;

use studyfrog_store::poll::prime;
use studyfrog_store::reindex::reindex;

use crate::session::{ServiceError, VaultInfo, VaultSession, vault_info};

use super::check::invalid;

/// Write `text` as a new file, via a temporary file so a crash cannot leave half a file.
pub fn write_new(path: &Path, text: &str) -> Result<(), ServiceError> {
    let io = |e: std::io::Error| ServiceError::Io(format!("{}: {e}", path.display()));
    let dir = path.parent().ok_or_else(|| invalid("no parent folder"))?;
    fs::create_dir_all(dir).map_err(io)?;
    let temp = dir.join(format!(
        ".{}.tmp",
        path.file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
    ));
    fs::write(&temp, text).map_err(io)?;
    fs::rename(&temp, path).map_err(io)
}

/// Bring the index up to date after a write and describe the vault.
pub fn refresh(session: &mut VaultSession) -> Result<VaultInfo, ServiceError> {
    reindex(&mut session.conn, &session.root).map_err(ServiceError::Store)?;
    session.poll = prime(&session.root).map_err(ServiceError::Store)?;
    vault_info(&session.root, &session.conn)
}
