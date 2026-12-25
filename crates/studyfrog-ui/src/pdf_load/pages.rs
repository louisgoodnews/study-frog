//! The viewer's page loading: page pictures and page text as they arrive.

use std::sync::Arc;

use studyfrog_pdf::render::Pixels;

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::pdf_cache::trim;
use crate::pdf_types::{PageKey, PdfEffect, PdfView, is_thumb};
use crate::pdf_ui::{fail, set_view};
use crate::state::State;

/// Ask for the page picture the viewer needs, unless it is already here, requested or failed.
pub(crate) fn need(state: &mut State, key: PageKey) -> Vec<Effect> {
    let Some(mut view) = state.pdf.clone() else {
        return Vec::new();
    };
    let known = view.pictures.iter().any(|(k, _)| *k == key)
        || view.requested.contains(&key)
        || view.failed.contains(&key);
    if known {
        return Vec::new();
    }
    view.requested.push(key);
    let ask = Effect::Pdf(PdfEffect::Render {
        path: view.path.clone(),
        key,
    });
    set_view(state, *view);
    vec![ask]
}

/// Store a rendered page picture, or record the failure, for the page the viewer asked for.
pub(crate) fn rendered(
    state: &mut State,
    path: String,
    key: PageKey,
    result: Result<Arc<Pixels>, String>,
) -> Vec<Effect> {
    let Some(mut view) = state.pdf.clone().filter(|v| v.path == path) else {
        return Vec::new();
    };
    view.requested.retain(|k| *k != key);
    match result {
        Ok(px) => {
            view.pictures.retain(|(k, _)| *k != key);
            view.pictures.push((key, px));
            trim(&mut view.pictures);
        }
        Err(e) => {
            view.failed.push(key);
            view.error = (!is_thumb(key)).then_some(e);
        }
    }
    set_view(state, *view);
    Vec::new()
}

/// Store the text of the page the viewer shows, or report that it could not be read.
pub(crate) fn text_loaded(
    state: &mut State,
    path: String,
    page: usize,
    result: Result<Arc<studyfrog_pdf::text::PageText>, String>,
) -> Vec<Effect> {
    let Some(view) = state
        .pdf
        .clone()
        .filter(|v| v.path == path && v.page == page)
    else {
        return Vec::new();
    };
    match result {
        Ok(text) => {
            set_view(
                state,
                PdfView {
                    mark_to_delete: None,
                    text: Some(text),
                    ..*view
                },
            );
            Vec::new()
        }
        Err(e) => {
            let page_num = (page + 1).to_string();
            let msg = label_args(
                &state.lang,
                "ui-pdf-page-text-failed",
                &[("page", &page_num), ("error", &e)],
            );
            fail(state, msg)
        }
    }
}
