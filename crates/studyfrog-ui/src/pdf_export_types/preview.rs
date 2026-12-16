//! The preview and the state of the PDF export dialog, with its defaults.

use studyfrog_pdf::render::Pixels;
use studyfrog_service::pdf_export::{ExportTarget, PdfExportOptions, default_pdf_export_options};

/// Pre-rendered preview of one page of the PDF.
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewPage {
    /// 1-based page number.
    pub page_number: usize,
    /// Headings found on this page.
    pub headings: Vec<String>,
    /// First lines of plain text on this page.
    pub snippet: String,
    /// Rendered page bitmap pixels (if rendered).
    pub pixels: Option<Pixels>,
}

/// Preview of a PDF export before writing to disk.
#[derive(Debug, Clone, PartialEq)]
pub struct PdfExportPreview {
    /// Total pages in the document.
    pub total_pages: usize,
    /// Number of items included.
    pub item_count: usize,
    /// Document title.
    pub title: String,
    /// Warnings produced during layout/export.
    pub warnings: Vec<String>,
    /// Previews of the first pages (up to 3).
    pub pages: Vec<PreviewPage>,
}

/// The state of the PDF export dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct PdfExportState {
    /// Target items or stack to export.
    pub target: ExportTarget,
    /// User-configurable options.
    pub options: PdfExportOptions,
    /// Destination path typed or picked.
    pub destination: String,
    /// Generated preview.
    pub preview: Option<PdfExportPreview>,
    /// Status message or details of where file went.
    pub status: Option<String>,
    /// An operation (export or preview) is running.
    pub busy: bool,
    /// Whether preview is currently loading.
    pub previewing: bool,
    /// Error message if last action failed.
    pub error: Option<String>,
}

/// Create a new PDF export dialog state with sensible defaults.
pub fn default_pdf_export_state(target: ExportTarget, destination: String) -> PdfExportState {
    PdfExportState {
        target,
        options: default_pdf_export_options(),
        destination,
        preview: None,
        status: None,
        busy: false,
        previewing: false,
        error: None,
    }
}
