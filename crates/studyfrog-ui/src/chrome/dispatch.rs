//! The chrome's message dispatch: routes each message to its handler and applies the chrome's own changes.
use super::focus;
use super::search::{pdf_results, search_edited, search_results};
use super::types::{Chrome, ChromeMsg, Menu};
use crate::effect::Effect;
use crate::state::State;

/// Opens `menu`, or closes it when it is the one open.
fn toggle_menu(state: &mut State, menu: Menu) {
    let opening = state.chrome.menu != Some(menu);
    state.chrome.menu = opening.then_some(menu);
}

/// Handle the chrome's messages. Its own changes are applied in place by [`apply`]; the messages
/// that call another module are handled here.
pub fn update(state: &mut State, msg: ChromeMsg) -> Vec<Effect> {
    match msg {
        ChromeMsg::History(m) => crate::history::update(state, m),
        _ => apply(state, msg),
    }
}

/// Applies the chrome's own messages to the state and returns their effects.
fn apply(state: &mut State, msg: ChromeMsg) -> Vec<Effect> {
    match msg {
        ChromeMsg::Quit(m) => crate::quit_ui::apply(state, m),
        ChromeMsg::ToggleSidebar => {
            state.chrome.sidebar_hidden = !state.chrome.sidebar_hidden;
            Vec::new()
        }
        ChromeMsg::ToggleZen => {
            state.chrome.zen = Some(!crate::zen::active(state));
            Vec::new()
        }
        ChromeMsg::ToggleMenu(menu) => {
            toggle_menu(state, menu);
            Vec::new()
        }
        ChromeMsg::CloseMenu => {
            state.chrome.menu = None;
            Vec::new()
        }
        ChromeMsg::SearchEdited(text) => search_edited(state, text),
        ChromeMsg::SearchResults(query, result) => {
            search_results(state, query, result);
            Vec::new()
        }
        ChromeMsg::SearchFocus | ChromeMsg::SearchFocusTaken(_) | ChromeMsg::SearchFocusLeft => {
            focus::apply(state, msg)
        }
        ChromeMsg::Notify(m) => crate::notify::apply(state, m),
        ChromeMsg::NotificationsLoaded(r) => crate::notify::loaded(state, r),
        ChromeMsg::PdfResults(query, result) => {
            pdf_results(state, query, result);
            Vec::new()
        }
        ChromeMsg::SearchClear => {
            state.chrome.search.clear();
            state.chrome.results.clear();
            state.chrome.pdf_results.clear();
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// Notifications the user has not read yet.
pub fn unread(c: &Chrome) -> usize {
    crate::notify::unread_count(&c.notifications)
}
