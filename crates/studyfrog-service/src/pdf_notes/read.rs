//! Reads a vault PDF and extracts the text of one page.

use std::sync::Arc;

use studyfrog_pdf::error::describe_pdf_error;
use studyfrog_pdf::text::{pdf_page_markdown, pdf_page_text};

use crate::session::{ServiceError, VaultSession};

use super::reflow::reflow;

/// Reads a vault PDF into memory, refusing paths that leave the vault or are not PDFs.
pub(super) fn read_pdf(session: &VaultSession, rel: &str) -> Result<Arc<Vec<u8>>, ServiceError> {
    let clean = !rel.starts_with('/') && !rel.split('/').any(|p| p == ".." || p.is_empty());
    if !clean || !rel.to_lowercase().ends_with(".pdf") {
        return Err(ServiceError::Invalid(
            "only PDF files inside the vault can be used".to_owned(),
        ));
    }
    let data = std::fs::read(session.root.join(rel))
        .map_err(|e| ServiceError::Io(format!("cannot read {rel}: {e}")))?;
    Ok(Arc::new(data))
}

/// Returns the Markdown text of one page, or a placeholder when the page has no text.
pub(super) fn page_text(bytes: &Arc<Vec<u8>>, page: usize) -> Result<String, ServiceError> {
    let md = pdf_page_markdown(bytes, page)
        .map_err(|e| ServiceError::Invalid(describe_pdf_error(&e)))?;
    let text = reflow(&md);
    if !text.trim().is_empty() {
        return Ok(text);
    }
    let picture = pdf_page_text(bytes, page).is_ok_and(|t| t.image_only);
    Ok(if picture {
        "(this page is a picture without text; reading text from pictures is not part of StudyFrog yet)"
            .to_owned()
    } else {
        "(this page has no text)".to_owned()
    })
}
