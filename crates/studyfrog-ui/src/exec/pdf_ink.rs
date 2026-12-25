//! The worker's side of the ink file beside a PDF: read it, or write it.

use studyfrog_config::pdf_ink::Stroke;
use studyfrog_service::pdf_ink::{load_ink, save_ink};

use crate::exec::Worker;
use crate::msg::Msg;
use crate::pdf_types::{PdfEffect, PdfMsg};
use crate::pdf_ui::ink_types::InkMsg;

/// Read the strokes of a PDF and say so to the viewer.
pub fn load(w: &Worker, rel: &str) -> Msg {
    let result = match &w.session {
        Some(s) => load_ink(s, rel).map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    Msg::Pdf(PdfMsg::Ink(InkMsg::Loaded(rel.to_owned(), result)))
}

/// The writes the viewer asks for: the strokes of a PDF, or a note from a page's handwriting.
pub fn write(w: &mut Worker, effect: PdfEffect, now_ns: i64) -> Msg {
    match effect {
        PdfEffect::SaveInk {
            path,
            strokes,
            pages,
        } => save(w, &path, &strokes, pages),
        PdfEffect::SaveInkNote(job) => crate::exec::pdf_ink::save_review(w, &job, now_ns),
        _ => Msg::Pdf(PdfMsg::Ink(InkMsg::Saved(Err("not a write".to_owned())))),
    }
}

/// Write a converted handwriting note on the worker. The text is kept on the screen if this fails.
pub fn save_review(
    w: &mut Worker,
    job: &crate::pdf_ui::review_types::ReviewJob,
    now_ns: i64,
) -> Msg {
    use studyfrog_service::create::fresh_id_source;
    use studyfrog_service::pdf_ink_note::{InkNoteRequest, note_from_ink};
    let result = match &mut w.session {
        Some(s) => fresh_id_source(u64::try_from(now_ns / 1_000_000).unwrap_or(0))
            .and_then(|ids| {
                let req = InkNoteRequest {
                    pdf: &job.path,
                    page: job.page,
                    text: &job.text,
                    folder: &job.folder,
                    recogniser: job.recogniser.as_deref(),
                };
                note_from_ink(s, &req, ids)
            })
            .map(|(info, made)| Box::new((info, made.path)))
            .map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    Msg::Pdf(PdfMsg::Review(
        crate::pdf_ui::review_types::ReviewMsg::Saved(result),
    ))
}

/// Write the strokes of a PDF (its ink file is removed when none is left).
pub fn save(w: &Worker, rel: &str, strokes: &[Stroke], pages: usize) -> Msg {
    let result = match &w.session {
        Some(s) => save_ink(s, rel, strokes, pages).map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    Msg::Pdf(PdfMsg::Ink(InkMsg::Saved(result)))
}
