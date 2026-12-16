//! Reads a source PDF from disk and writes a new PDF file in place.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use studyfrog_pdf::PdfBytes;

use crate::session::ServiceError;

use super::paths::source_path;

/// Reads the bytes of a source PDF, resolving its path first.
pub(super) fn read_source(root: &Path, s: &str) -> Result<PdfBytes, ServiceError> {
    let path = source_path(root, s)?;
    let data = fs::read(&path).map_err(|e| ServiceError::Io(format!("cannot read {s}: {e}")))?;
    Ok(Arc::new(data))
}

/// Writes a new PDF through a temporary file, so a failed write leaves no half-written target.
pub(super) fn write_new(target: &Path, bytes: &[u8]) -> Result<(), ServiceError> {
    let temp = target.with_extension("pdf.tmp");
    fs::write(&temp, bytes)
        .and_then(|()| fs::rename(&temp, target))
        .map_err(|e| ServiceError::Io(format!("cannot write {}: {e}", target.display())))
}
