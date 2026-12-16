//! The `source` value that links a note or card back to a page of its PDF.

/// The `source` value that leads to a page (1-based in the text).
pub fn source_of(pdf: &str, page: usize) -> String {
    format!("{pdf}#page={}", page + 1)
}
