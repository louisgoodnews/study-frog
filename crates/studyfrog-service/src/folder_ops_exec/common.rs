//! Helpers shared by the folder operations: an I/O error as a service error, and the index refresh after a change.

use studyfrog_store::poll::prime;
use studyfrog_store::reindex::reindex;

use crate::session::{ServiceError, VaultInfo, VaultSession, vault_info};

/// Wraps an I/O error about one path as a service error.
pub(super) fn io_err(path: &str, err: &std::io::Error) -> ServiceError {
    ServiceError::Io(format!("{path}: {err}"))
}

/// Re-reads the index and the poll state after a change, and returns the vault's info.
pub(super) fn refresh(session: &mut VaultSession) -> Result<VaultInfo, ServiceError> {
    reindex(&mut session.conn, &session.root).map_err(ServiceError::Store)?;
    session.poll = prime(&session.root).map_err(ServiceError::Store)?;
    vault_info(&session.root, &session.conn)
}
