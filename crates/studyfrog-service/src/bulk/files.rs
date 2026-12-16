//! Files of a bulk change: the error for a file that failed, and moving an item into another stack.

use std::fs;
use std::path::Path;

use crate::session::{ServiceError, VaultSession};

/// A file error as a service error, naming the path it is about.
pub(super) fn io(path: &str, e: &std::io::Error) -> ServiceError {
    ServiceError::Io(format!("{path}: {e}"))
}

/// A free file name in `dir` for `name`: itself, or with `-2`, `-3`, ... before the extension.
fn free_name(dir: &Path, name: &str) -> String {
    let (stem, ext) = name.rsplit_once('.').map_or((name, ""), |(s, e)| (s, e));
    let dot = if ext.is_empty() { "" } else { "." };
    std::iter::once(name.to_owned())
        .chain((2..).map(|n| format!("{stem}-{n}{dot}{ext}")))
        .find(|n| !dir.join(n).exists())
        .unwrap_or_else(|| name.to_owned())
}

/// Move the file at `path` into the stack `folder`; returns its new vault-relative path.
pub(super) fn move_to(
    session: &VaultSession,
    path: &str,
    folder: &str,
) -> Result<String, ServiceError> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let dir = session.root.join(folder);
    fs::create_dir_all(&dir).map_err(|e| io(folder, &e))?;
    let target = format!("{folder}/{}", free_name(&dir, name));
    fs::rename(session.root.join(path), session.root.join(&target)).map_err(|e| io(path, &e))?;
    Ok(target)
}
