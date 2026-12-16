//! Turning course material into chunks: from Markdown notes, or from the text of a lecture PDF.

use studyfrog_rehearsal::curriculum::{Chunk, chunk_markdown};

/// The notes of a Markdown file as chunks.
pub fn chunks_of_markdown(md: &str) -> Vec<Chunk> {
    chunk_markdown(md)
}

/// The text of a lecture PDF as chunks.
pub fn chunks_of_pdf(bytes: &[u8]) -> Result<Vec<Chunk>, String> {
    let pages = studyfrog_pdf::text::pdf_all_text(&std::sync::Arc::new(bytes.to_vec()))
        .map_err(|e| studyfrog_pdf::error::describe_pdf_error(&e))?;
    let text = pages
        .iter()
        .map(|p| p.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    Ok(chunk_markdown(&text))
}
