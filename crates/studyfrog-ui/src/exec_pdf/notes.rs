//! Notes and items made from a PDF: a note from a range of pages, and the items a PDF has made.
use studyfrog_service::create::fresh_id_source;
use studyfrog_service::pdf_notes::{NoteRequest, note_from_pdf};
use studyfrog_store::pdf_notes::items_made_from;

use crate::exec::Worker;
use crate::msg::Msg;
use crate::pdf_extract_types::ExtractMsg;
use crate::pdf_types::PdfMsg;

/// Write a note from a range of pages of a PDF, with its selection and pictures, and report its path.
pub(super) fn make_note(
    w: &mut Worker,
    now_ns: i64,
    pdf: &str,
    pages: (usize, usize),
    (selection, folder, title, pictures): (Option<&str>, &str, &str, &[String]),
) -> Msg {
    let result = match &mut w.session {
        Some(s) => fresh_id_source(u64::try_from(now_ns / 1_000_000).unwrap_or(0))
            .and_then(|ids| {
                let req = NoteRequest {
                    pdf,
                    first: pages.0,
                    last: pages.1,
                    selection,
                    folder,
                    title,
                    pictures,
                };
                note_from_pdf(s, &req, ids)
            })
            .map(|(info, made)| Box::new((info, made.path)))
            .map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    Msg::Pdf(PdfMsg::Extract(ExtractMsg::Made(result)))
}

/// Report the items made from a PDF, for the viewer's list.
pub(super) fn sourced(w: &Worker, pdf: &str) -> Msg {
    let result = match &w.session {
        Some(s) => items_made_from(&s.conn, pdf, None).map_err(|e| e.to_string()),
        None => Ok(Vec::new()),
    };
    Msg::Pdf(PdfMsg::Extract(ExtractMsg::Sourced(pdf.to_owned(), result)))
}
