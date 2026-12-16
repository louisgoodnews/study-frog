//! The request and result types of writing a new PDF.

use studyfrog_config::pdf_marks::PdfMark;
use studyfrog_pdf::edit::{PageSpec, Properties};

/// What to write.
#[derive(Debug, Clone, PartialEq)]
pub struct SaveRequest {
    /// The files the pages come from: vault-relative paths, or absolute paths of files picked elsewhere.
    pub sources: Vec<String>,
    /// The pages of the result, in order.
    pub plan: Vec<PageSpec>,
    /// Vault-relative path of the new file.
    pub out: String,
    /// The highlights and notes of the first source, to be written into the copy.
    pub marks: Vec<PdfMark>,
    /// New properties, if any.
    pub props: Option<Properties>,
}

/// What was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedCopy {
    /// Vault-relative path of the new file.
    pub path: String,
    /// Its page count.
    pub pages: usize,
    /// Marks left out because their page is rotated.
    pub skipped_marks: usize,
}
