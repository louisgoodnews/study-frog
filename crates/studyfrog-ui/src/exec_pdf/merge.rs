//! Picking a PDF to merge into an arrangement: the native dialog, then the page count.
use studyfrog_service::pdf_ops::pdf_page_total;

use crate::exec::Worker;
use crate::msg::Msg;
use crate::pdf_arrange_types::ArrangeMsg;
use crate::pdf_types::PdfMsg;
use crate::view::help::tr;

/// Ask for a PDF with the native dialog and count its pages.
pub(super) fn pick_merge(w: &Worker) -> Msg {
    let (Some(pick), Some(session)) = (w.file_picker, w.session.as_ref()) else {
        return Msg::Pdf(PdfMsg::Arrange(ArrangeMsg::FileAdded(Err(tr(
            "ui-exec-no-file-dialog",
        )))));
    };
    let result = match pick(&["pdf"]) {
        None => Ok(None),
        Some(path) => {
            let path = path.display().to_string();
            pdf_page_total(session, &path)
                .map(|n| Some((path, n)))
                .map_err(|e| e.to_string())
        }
    };
    Msg::Pdf(PdfMsg::Arrange(ArrangeMsg::FileAdded(result)))
}
