//! The worker's side of the ink file beside a PDF: read it, or write it.

use studyfrog_config::pdf_ink::Stroke;
use studyfrog_service::pdf_ink::{load_ink, save_ink};

use crate::exec::Worker;
use crate::msg::Msg;
use crate::pdf_types::PdfMsg;
use crate::pdf_ui::ink_types::InkMsg;

/// Read the strokes of a PDF and say so to the viewer.
pub fn load(w: &Worker, rel: &str) -> Msg {
    let result = match &w.session {
        Some(s) => load_ink(s, rel).map_err(|e| e.to_string()),
        None => Err("no vault is open".to_owned()),
    };
    Msg::Pdf(PdfMsg::Ink(InkMsg::Loaded(rel.to_owned(), result)))
}

/// Write the strokes of a PDF (its ink file is removed when none is left).
pub fn save(w: &Worker, rel: &str, strokes: &[Stroke], pages: usize) -> Msg {
    let result = match &w.session {
        Some(s) => save_ink(s, rel, strokes, pages).map_err(|e| e.to_string()),
        None => Err("no vault is open".to_owned()),
    };
    Msg::Pdf(PdfMsg::Ink(InkMsg::Saved(result)))
}
