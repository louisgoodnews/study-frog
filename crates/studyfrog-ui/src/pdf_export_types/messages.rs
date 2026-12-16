//! The jobs and messages of the PDF export dialog.

use std::path::PathBuf;

use studyfrog_pdf::write::{Margins, PageSize};
use studyfrog_service::pdf_export::{ExportTarget, PdfExportOptions, PdfExportOutcome};

use super::preview::PdfExportPreview;

/// What the worker is asked to do for PDF export.
#[derive(Debug, Clone, PartialEq)]
pub enum PdfExportJob {
    /// Generate a preview of the export.
    Preview {
        /// Which items to include.
        target: ExportTarget,
        /// Document options.
        options: PdfExportOptions,
    },
    /// Browse for a destination file.
    Browse,
    /// Write the PDF to destination.
    Export {
        /// Which items to include.
        target: ExportTarget,
        /// Document options.
        options: PdfExportOptions,
        /// Output file destination.
        destination: PathBuf,
    },
}

/// Messages of the PDF export dialog.
#[derive(Debug, Clone, PartialEq)]
pub enum PdfExportMsg {
    /// Open the PDF export dialog for a target.
    Open(ExportTarget),
    /// Set page size.
    SetPageSize(PageSize),
    /// Set margins.
    SetMargins(Margins),
    /// Set font size in points.
    SetFontSize(f32),
    /// Toggle title page.
    SetTitlePage(bool),
    /// Toggle table of contents.
    SetToc(bool),
    /// Toggle page numbers.
    SetPageNumbers(bool),
    /// Toggle answers of cards and questions.
    SetShowAnswers(bool),
    /// Edit the destination path.
    EditDestination(String),
    /// Clicked Browse button to choose file.
    BrowseDestination,
    /// Destination was chosen from picker.
    DestinationPicked(Option<String>),
    /// Preview is ready.
    PreviewReady(Result<PdfExportPreview, String>),
    /// Submit export.
    Submit,
    /// Export completed.
    Exported(Result<PdfExportOutcome, String>),
    /// Close the dialog.
    Close,
}
