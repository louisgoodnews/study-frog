//! The global search: the query text, the items and PDFs it finds, and the answers that land in the state.
use crate::effect::{Effect, EffectBrowse};
use crate::model::ui_language::label_args;
use crate::pdf_types::PdfEffect;
use crate::state::{Notice, NoticeKind, State};
use studyfrog_store::overview::ItemRow;

/// Most search results shown.
pub const MAX_RESULTS: usize = 10;

/// Records the search text. An empty query clears the results; a non-empty one asks for the items and PDFs.
pub(super) fn search_edited(state: &mut State, text: String) -> Vec<Effect> {
    let query = text.trim().to_owned();
    if query.is_empty() {
        state.chrome.results.clear();
        state.chrome.pdf_results.clear();
    }
    let effects = if query.is_empty() || state.vault.is_none() {
        Vec::new()
    } else {
        vec![
            Effect::Browse(EffectBrowse::SearchItems(query.clone())),
            Effect::Pdf(PdfEffect::Search(query)),
        ]
    };
    state.chrome.search = text;
    effects
}

/// Keeps the item results of the query that is still typed, and reports a failed search as a notice.
pub(super) fn search_results(
    state: &mut State,
    query: String,
    result: Result<Vec<ItemRow>, String>,
) {
    if query != state.chrome.search.trim() {
        return; // an answer to something typed since
    }
    match result {
        Ok(results) => state.chrome.results = results,
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(&state.lang, "ui-misc-search-failed", &[("error", &e)]),
            });
        }
    }
}

/// Keeps the PDF results of the query that is still typed; a failed search keeps none.
pub(super) fn pdf_results(
    state: &mut State,
    query: String,
    result: Result<Vec<studyfrog_store::pdf_search::PdfHit>, String>,
) {
    if query == state.chrome.search.trim() {
        state.chrome.pdf_results = result.unwrap_or_default();
    }
}
