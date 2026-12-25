//! Reading a page's handwriting on the worker (STORY-0267): the approved model is opened, then every line of the page
//! is read. Nothing is written; the text goes back to the review, which shows it for the person to check.

use std::sync::Arc;

use studyfrog_config::pdf_ink::Stroke;
use studyfrog_service::pdf_recognise::{convert_page, convert_selection};
use studyfrog_slm::recogniser::{RecogniseError, Recogniser};

use crate::exec::Worker;
use crate::msg::Msg;
use crate::pdf_types::PdfMsg;
use crate::pdf_ui::review_types::ReviewMsg;

/// Opens the approved model from the models folder, or says why it cannot: no folder is known, or the host has no
/// recogniser. The opener itself refuses a missing file or an unapproved hash, and keeps the verified record (DEC-0103).
fn opened_model(w: &mut Worker) -> Result<Box<dyn Recogniser>, RecogniseError> {
    match (w.recogniser, w.models_dir.as_deref()) {
        (Some(open), Some(models)) => open(models, &mut w.verified_model),
        (Some(_), None) => Err(RecogniseError::ModelMissing(
            "no data directory is known".to_owned(),
        )),
        (None, _) => Err(RecogniseError::ModelMissing(
            "this build has no handwriting recogniser".to_owned(),
        )),
    }
}

/// Reads the strokes of one page (0-based) and reports `(text, recogniser_name)`, or why it could not be read.
pub(super) fn recognise(w: &mut Worker, page: usize, strokes: &Arc<Vec<Stroke>>) -> Msg {
    let result = opened_model(w).and_then(|model| {
        let name = model.name().to_owned();
        convert_page(strokes, page, &*model).map(|text| (text, name))
    });
    Msg::Pdf(PdfMsg::Review(ReviewMsg::Recognised(result)))
}

/// Reads the selected strokes by ID and reports `(text, recogniser_name)`, or why they could not be read.
pub(super) fn recognise_selection(w: &mut Worker, strokes: &Arc<Vec<Stroke>>, ids: &[u32]) -> Msg {
    let result = opened_model(w).and_then(|model| {
        let name = model.name().to_owned();
        convert_selection(strokes, ids, &*model).map(|text| (text, name))
    });
    Msg::Pdf(PdfMsg::Review(ReviewMsg::Recognised(result)))
}
