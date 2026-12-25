//! Links of a PDF page: pages are followed at once, addresses only after the user says yes. Pure; works on the state in
//! place.

use studyfrog_pdf::links::LinkTarget;

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::pdf_link_types::LinkMsg;
use crate::pdf_ui::{fail, go_to};
use crate::state::State;

/// Kinds of address that may be offered for opening.
const SCHEMES: [&str; 3] = ["http://", "https://", "mailto:"];

/// True when the address starts with a kind that may be opened.
pub fn openable(uri: &str) -> bool {
    let lower = uri.trim().to_lowercase();
    SCHEMES.iter().any(|s| lower.starts_with(s)) && !uri.chars().any(char::is_control)
}

/// Sets the address waiting for the user's yes (or clears it), and the mark it shows.
fn set_pending(state: &mut State, link: Option<String>) {
    if let Some(v) = state.pdf.as_mut() {
        v.mark_to_delete = None;
        v.pending_link = link;
    }
}

/// Applies one link message to the state in place and returns its effects.
pub(crate) fn apply(state: &mut State, msg: LinkMsg) -> Vec<Effect> {
    match msg {
        LinkMsg::Click(LinkTarget::Page(p)) => go_to(state, p),
        LinkMsg::Click(LinkTarget::Uri(uri)) if openable(&uri) => {
            set_pending(state, Some(uri.trim().to_owned()));
            Vec::new()
        }
        LinkMsg::Click(LinkTarget::Uri(uri)) => {
            let shown: String = uri.chars().take(60).collect();
            set_pending(state, None);
            let msg = label_args(&state.lang, "ui-pdf-link-unsupported", &[("uri", &shown)]);
            fail(state, msg)
        }
        LinkMsg::Approve | LinkMsg::Dismiss => {
            set_pending(state, None);
            Vec::new()
        }
    }
}
