//! Rewriting the vault's Markdown so that links to a renamed PDF name its new path.

use std::fs;

use studyfrog_store::vault::list_markdown;

use super::io;
use crate::session::{ServiceError, VaultSession};

/// Replace `old` by `new` in every Markdown file of the vault that mentions it; returns how many files changed.
pub(super) fn rewrite_references(
    session: &VaultSession,
    old: &str,
    new: &str,
) -> Result<usize, ServiceError> {
    let mut changed = 0;
    for file in list_markdown(&session.root).map_err(ServiceError::Store)? {
        let text = fs::read_to_string(&file.abs).map_err(|e| io(&file.abs, &e))?;
        if !text.contains(old) {
            continue;
        }
        let temp = file.abs.with_extension("md.tmp");
        fs::write(&temp, text.replace(old, new))
            .and_then(|()| fs::rename(&temp, &file.abs))
            .map_err(|e| io(&file.abs, &e))?;
        changed += 1;
    }
    Ok(changed)
}
