//! Pre-export checks: destination path validation and cancellation polling.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::folder_ops_path::is_hostile_segment;
use crate::pdf_export_types::PdfExportError;
use crate::session::VaultSession;

/// Rejects a destination that is empty, is not a .pdf file, has a hostile name, or is in the index directory.
pub(super) fn is_hostile_path(dest: &Path, session: &VaultSession) -> Result<(), PdfExportError> {
    let path_str = dest.to_string_lossy();
    if path_str.trim().is_empty() || path_str.contains('\0') {
        return Err(PdfExportError::HostilePath(
            "empty or null byte".to_string(),
        ));
    }

    let ext = dest
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    if ext.as_deref() != Some("pdf") {
        return Err(PdfExportError::HostilePath(
            "file must end with .pdf".to_string(),
        ));
    }

    let file_stem = dest
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    if is_hostile_segment(file_stem) {
        return Err(PdfExportError::HostilePath(format!(
            "invalid file name: {file_stem}"
        )));
    }

    if let Ok(rel) = dest.strip_prefix(&session.root)
        && rel.starts_with(".studyfrog")
    {
        return Err(PdfExportError::HostilePath(
            "cannot write into internal index directory".to_string(),
        ));
    }

    Ok(())
}

/// Returns `Cancelled` when the caller has raised the cancellation flag, so the export stops between steps.
pub(super) fn check_cancelled(cancel: Option<&AtomicBool>) -> Result<(), PdfExportError> {
    if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
        return Err(PdfExportError::Cancelled);
    }
    Ok(())
}
