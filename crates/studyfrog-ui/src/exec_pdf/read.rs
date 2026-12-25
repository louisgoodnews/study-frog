//! Reading a PDF for the viewer: its structure, one page drawn, or the words of one page.
use std::sync::Arc;

use studyfrog_pdf::PdfBytes;
use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::error::describe_pdf_error;
use studyfrog_pdf::render::pdf_render_page;
use studyfrog_pdf::text::pdf_page_text;

use crate::exec::Worker;
use crate::msg::Msg;
use crate::pdf_types::{PageKey, PdfMsg};
use crate::view::help::{tr, tr_args};

/// A path inside the vault: relative, no `..`, ends in `.pdf`.
fn is_vault_pdf(rel: &str) -> bool {
    let clean = !rel.starts_with('/') && !rel.split('/').any(|p| p == ".." || p.is_empty());
    clean && rel.to_lowercase().ends_with(".pdf")
}

/// The bytes of `rel`, from the cache when it is the file read last.
fn bytes_of(w: &mut Worker, rel: &str) -> Result<PdfBytes, String> {
    if let Some((cached, bytes)) = &w.pdf_bytes
        && cached == rel
    {
        return Ok(bytes.clone());
    }
    let session = w.session.as_ref().ok_or_else(|| tr("ui-exec-no-vault"))?;
    let path = if is_vault_pdf(rel) {
        session.root.join(rel)
    } else {
        std::path::PathBuf::from(rel)
    };
    let data = std::fs::read(&path)
        .map_err(|e| tr_args("ui-exec-cannot-read-file", &[("error", &e.to_string())]))?;
    let bytes: PdfBytes = Arc::new(data);
    w.pdf_bytes = Some((rel.to_owned(), bytes.clone()));
    Ok(bytes)
}

/// Read the structure of a PDF.
pub fn open(w: &mut Worker, rel: &str) -> Msg {
    w.pdf_bytes = None;
    let result = bytes_of(w, rel)
        .and_then(|b| pdf_info(&b).map_err(|e| describe_pdf_error(&e)))
        .map(Box::new);
    Msg::Pdf(PdfMsg::Opened(rel.to_owned(), result))
}

/// Draw one page.
pub fn render(w: &mut Worker, rel: &str, key: PageKey) -> Msg {
    let scale = key.scale_milli as f32 / 1000.0;
    let result = bytes_of(w, rel)
        .and_then(|b| pdf_render_page(&b, key.page, scale).map_err(|e| describe_pdf_error(&e)))
        .map(Arc::new);
    Msg::Pdf(PdfMsg::Rendered(rel.to_owned(), key, result))
}

/// Read the words of one page.
pub fn text(w: &mut Worker, rel: &str, page: usize) -> Msg {
    let result = bytes_of(w, rel)
        .and_then(|b| pdf_page_text(&b, page).map_err(|e| describe_pdf_error(&e)))
        .map(Arc::new);
    Msg::Pdf(PdfMsg::TextLoaded(rel.to_owned(), page, result))
}
