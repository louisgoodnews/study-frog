//! Opening handwriting review for the currently selected strokes on a PDF page.

use crate::effect::Effect;
use crate::model::ui_language::label;
use crate::pdf_types::PdfEffect;
use crate::pdf_ui::fail;
use crate::pdf_ui::review_types::{Reading, Review};
use crate::state::State;

/// Opens handwriting review for the selected strokes on the shown page, or refuses when none are selected.
pub(super) fn open_selection(state: &mut State) -> Vec<Effect> {
    let Some(view) = state.pdf.as_ref() else {
        return Vec::new();
    };
    let page = view.page;
    let ids: Vec<u32> = view
        .selected_strokes
        .iter()
        .copied()
        .filter(|id| view.ink.iter().any(|s| s.id == *id && s.page == page))
        .collect();
    if ids.is_empty() {
        let msg = if state.lang.catalogue.is_some() {
            label(&state.lang, "pdf-ink-no-selection").into_owned()
        } else {
            "Select one or more strokes first.".to_owned()
        };
        return fail(state, msg);
    }
    let strokes = view.ink.clone();
    if let Some(v) = state.pdf.as_mut() {
        v.review = Some(Review {
            page,
            text: String::new(),
            busy: false,
            reading: Reading::Busy,
            recogniser: None,
        });
    }
    vec![Effect::Pdf(PdfEffect::RecogniseSelection { strokes, ids })]
}
