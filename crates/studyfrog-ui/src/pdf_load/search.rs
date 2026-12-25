//! The viewer's search: the search text, the pages found and jumping between them.

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::pdf_types::{PdfEffect, PdfView};
use crate::pdf_ui::{fail, go_to, set_view};
use crate::state::State;

/// Set the search text and start a search for it, or clear the found pages when it is empty.
pub(crate) fn query(state: &mut State, text: String) -> Vec<Effect> {
    let Some(view) = state.pdf.clone() else {
        return Vec::new();
    };
    let q = text.trim().to_owned();
    let ask = (!q.is_empty()).then(|| {
        Effect::Pdf(PdfEffect::Find {
            path: view.path.clone(),
            query: q.clone(),
        })
    });
    let found = if q.is_empty() {
        Vec::new()
    } else {
        view.found.clone()
    };
    set_view(
        state,
        PdfView {
            mark_to_delete: None,
            query: text,
            found,
            ..*view
        },
    );
    ask.into_iter().collect()
}

/// Store the pages a search found and jump to the first one at or after the current page.
pub(crate) fn found(
    state: &mut State,
    path: String,
    q: String,
    result: Result<Vec<usize>, String>,
) -> Vec<Effect> {
    let Some(view) = state
        .pdf
        .clone()
        .filter(|v| v.path == path && v.query.trim() == q)
    else {
        return Vec::new();
    };
    match result {
        Ok(pages) => {
            let jump = pages
                .iter()
                .copied()
                .find(|p| *p >= view.page)
                .or(pages.first().copied());
            set_view(
                state,
                PdfView {
                    mark_to_delete: None,
                    found: pages,
                    ..*view
                },
            );
            jump.map_or_else(Vec::new, |p| go_to(state, p))
        }
        Err(e) => {
            let msg = label_args(&state.lang, "ui-pdf-search-failed", &[("error", &e)]);
            fail(state, msg)
        }
    }
}

/// Jump to the next or previous found page, wrapping around the ends.
pub(crate) fn hit(state: &mut State, forward: bool) -> Vec<Effect> {
    let Some(view) = state.pdf.clone() else {
        return Vec::new();
    };
    let target = if forward {
        view.found
            .iter()
            .copied()
            .find(|p| *p > view.page)
            .or(view.found.first().copied())
    } else {
        view.found
            .iter()
            .rev()
            .copied()
            .find(|p| *p < view.page)
            .or(view.found.last().copied())
    };
    target.map_or_else(Vec::new, |p| go_to(state, p))
}
