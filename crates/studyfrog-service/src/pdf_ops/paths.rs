//! Vault paths for PDFs: a name must be safe, and a new file needs a free place.

use std::path::{Path, PathBuf};

use crate::session::ServiceError;

/// Builds the error for a request the user must correct, with the given message.
pub(super) fn invalid(text: impl Into<String>) -> ServiceError {
    ServiceError::Invalid(text.into())
}

/// True for a vault-relative path that stays inside the vault: no leading slash, no parent step, no empty part.
fn clean(rel: &str) -> bool {
    !rel.starts_with('/') && !rel.split('/').any(|p| p == ".." || p.is_empty())
}

/// Resolves a source: an absolute path as given, or a vault path that must be a PDF inside the vault.
pub(super) fn source_path(root: &Path, s: &str) -> Result<PathBuf, ServiceError> {
    if Path::new(s).is_absolute() {
        return Ok(PathBuf::from(s));
    }
    if clean(s) && s.to_lowercase().ends_with(".pdf") {
        return Ok(root.join(s));
    }
    Err(invalid("only PDF files can be used"))
}

/// The target of a new file: inside the vault, a `.pdf`, in a folder that exists, not taken yet.
pub(super) fn target_of(root: &Path, out: &str) -> Result<PathBuf, ServiceError> {
    if !clean(out) || !out.to_lowercase().ends_with(".pdf") {
        return Err(invalid(
            "the new file needs a name ending in .pdf, inside the vault",
        ));
    }
    let target = root.join(out);
    if target.exists() {
        return Err(invalid(format!(
            "{out} already exists; choose another name"
        )));
    }
    if target.parent().is_some_and(|p| !p.is_dir()) {
        return Err(invalid("the folder for the new file does not exist"));
    }
    Ok(target)
}
