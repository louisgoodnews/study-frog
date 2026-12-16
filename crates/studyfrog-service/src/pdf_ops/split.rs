//! Counts the pages of a PDF and cuts it into one new file per page range.

use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::edit::pdf_extract_ranges;
use studyfrog_pdf::error::describe_pdf_error;

use crate::session::{ServiceError, VaultSession};

use super::io::{read_source, write_new};
use super::paths::{invalid, target_of};

/// The number of pages of a PDF, for a file about to be merged.
pub fn pdf_page_total(session: &VaultSession, source: &str) -> Result<usize, ServiceError> {
    let bytes = read_source(&session.root, source)?;
    pdf_info(&bytes)
        .map(|i| i.page_count)
        .map_err(|e| invalid(describe_pdf_error(&e)))
}

/// Cut a PDF into one new file per range, next to it, named after the pages. Nothing is written if a name is taken.
pub fn split_pdf(
    session: &VaultSession,
    rel: &str,
    ranges: &[(usize, usize)],
) -> Result<Vec<String>, ServiceError> {
    let bytes = read_source(&session.root, rel)?;
    let stem = rel
        .strip_suffix(".pdf")
        .or_else(|| rel.strip_suffix(".PDF"))
        .unwrap_or(rel);
    let names: Vec<String> = ranges
        .iter()
        .map(|(a, b)| format!("{stem}-pages-{}-{}.pdf", a + 1, b + 1))
        .collect();
    let targets = names
        .iter()
        .map(|n| target_of(&session.root, n))
        .collect::<Result<Vec<_>, _>>()?;
    for (range, target) in ranges.iter().zip(&targets) {
        let part = pdf_extract_ranges(&bytes, std::slice::from_ref(range))
            .map_err(|e| invalid(describe_pdf_error(&e)))?;
        write_new(target, &part)?;
    }
    Ok(names)
}
