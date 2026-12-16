//! Undoing a bulk change: the files of its snapshot are put back as they were.

use std::fs;

use crate::create::write_new;
use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::apply::refresh;
use super::files::io;
use super::types::Snapshot;

/// Put the files of a snapshot back as they were, in reverse order.
pub fn bulk_undo(
    session: &mut VaultSession,
    snapshot: &Snapshot,
) -> Result<VaultInfo, ServiceError> {
    for (path, text) in snapshot.0.iter().rev() {
        let file = session.root.join(path);
        match text {
            Some(t) => write_new(&file, t)?,
            None => {
                if file.exists() {
                    fs::remove_file(&file).map_err(|e| io(path, &e))?;
                }
            }
        }
    }
    refresh(session)
}
