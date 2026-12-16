//! Atomic write of a finished PDF: a temporary file beside the destination, then a rename.

use std::fs;
use std::path::Path;

use chrono::Utc;

use crate::pdf_export_types::PdfExportError;

/// Writes the PDF bytes to a temporary file beside the destination, then renames it into place.
pub(super) fn atomic_write_pdf(dest: &Path, bytes: &[u8]) -> Result<(), PdfExportError> {
    let parent = dest.parent().unwrap_or_else(|| Path::new("."));
    if !parent.as_os_str().is_empty() && !parent.exists() {
        fs::create_dir_all(parent)
            .map_err(|e| PdfExportError::Io(format!("could not create directory: {e}")))?;
    }

    let temp_name = format!(
        ".tmp-export-{}-{}.pdf",
        std::process::id(),
        Utc::now().timestamp_millis()
    );
    let temp_path = parent.join(temp_name);

    let write_res = (|| -> Result<(), std::io::Error> {
        fs::write(&temp_path, bytes)?;
        fs::rename(&temp_path, dest)?;
        Ok(())
    })();

    if let Err(e) = write_res {
        let _ = fs::remove_file(&temp_path);
        return Err(PdfExportError::Io(format!(
            "failed writing destination {}: {e}",
            dest.display()
        )));
    }

    Ok(())
}
