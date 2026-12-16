//! Maps SQLite errors into export errors.

use crate::pdf_export_types::PdfExportError;

/// Turns a SQLite failure into a store error, keeping its message for the export report.
pub(super) fn err_sql(e: rusqlite::Error) -> PdfExportError {
    PdfExportError::Store(e.to_string())
}
