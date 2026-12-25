//! Loading and saving the marks of a PDF in the open vault.
use studyfrog_config::pdf_marks::PdfMark;
use studyfrog_service::pdf_marks::{load_marks, mark_pages_now, save_marks};
use studyfrog_service::session::ServiceError;

use crate::exec::Worker;
use crate::msg::Msg;
use crate::pdf_mark_types::MarkMsg;
use crate::pdf_types::PdfMsg;

/// Load the marks of a PDF and the pages they are on, and report them to the viewer.
pub(super) fn load_marks_msg(w: &Worker, rel: &str) -> Msg {
    let result = match &w.session {
        Some(s) => load_marks(s, rel).and_then(|marks| {
            let now = mark_pages_now(s, rel, &marks)?;
            Ok(Box::new((marks, now)))
        }),
        None => Err(ServiceError::Invalid(crate::view::help::tr(
            "ui-exec-no-vault",
        ))),
    };
    Msg::Pdf(PdfMsg::Marks(MarkMsg::Loaded(
        rel.to_owned(),
        result.map_err(|e| e.to_string()),
    )))
}

/// Save the marks of a PDF into the vault and report the result.
pub(super) fn save_marks_msg(w: &mut Worker, rel: &str, marks: &[PdfMark]) -> Msg {
    let result = match &mut w.session {
        Some(s) => save_marks(s, rel, marks).map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    Msg::Pdf(PdfMsg::Marks(MarkMsg::Saved(result)))
}
