//! The window chrome: the sidebar, the top-bar menus, the global search and the notification list.
//! Pure: no egui, no I/O.
use crate::effect::EffectBrowse;

use studyfrog_store::overview::ItemRow;

use crate::effect::Effect;
use crate::pdf_types::PdfEffect;
use crate::state::{Notice, NoticeKind, State};

pub mod focus;

pub use crate::notify::MAX_NOTIFICATIONS;
/// Most search results shown.
pub const MAX_RESULTS: usize = 10;
/// Most characters of the vault name shown in the top bar before it is cut with an ellipsis.
pub const MAX_VAULT_NAME: usize = 24;

/// The vault's folder name for the top bar, cut to [`MAX_VAULT_NAME`] characters with an ellipsis. The path is
/// not part of it (the bar's tooltip carries the full path).
pub fn vault_label(root: &str) -> String {
    let name = root
        .rsplit(['/', '\\'])
        .find(|part| !part.is_empty())
        .unwrap_or(root);
    if name.chars().count() <= MAX_VAULT_NAME {
        return name.to_owned();
    }
    let cut: String = name.chars().take(MAX_VAULT_NAME - 1).collect();
    format!("{}…", cut.trim_end())
}

/// The menu opened from the top bar (at most one at a time).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    /// Switch to another vault.
    Vaults,
    /// Recent notices.
    Notifications,
    /// About, and closing the vault.
    Profile,
    /// The places visited, to jump to.
    History,
}

/// What the chrome shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Chrome {
    /// The sidebar is folded away.
    pub sidebar_hidden: bool,
    /// Zen mode chosen by the user (`None`: follow the automatic choice, see `zen::active`).
    pub zen: Option<bool>,
    /// The open menu.
    pub menu: Option<Menu>,
    /// The global search text.
    pub search: String,
    /// The search field was asked to take the keyboard (`search --focus`) and has not yet.
    pub search_focus: bool,
    /// The search field that has the keyboard, once one took it.
    pub focused: Option<String>,
    /// Items matching the search.
    pub results: Vec<ItemRow>,
    /// PDFs and pages matching the search.
    pub pdf_results: Vec<studyfrog_store::pdf_search::PdfHit>,
    /// The notification list, oldest first.
    pub notifications: Vec<crate::notify::Notification>,
    /// The next notification id.
    pub next_id: u64,
    /// Which notifications the panel lists.
    pub notify_filter: crate::notify::NotifyFilter,
    /// The vault whose stored list this one is.
    pub notify_vault: Option<String>,
    /// The stored list has been read, so changes are stored too.
    pub notify_loaded: bool,
    /// The user chose Exit: the window is to be closed.
    pub quit: bool,
}

/// Messages of the chrome.
#[derive(Debug, Clone, PartialEq)]
pub enum ChromeMsg {
    /// Show or fold the sidebar.
    ToggleSidebar,
    /// Zen mode on or off (Ctrl+Shift+F, F11, or the top bar's button).
    ToggleZen,
    /// Open the menu, or close it when it is the one open.
    ToggleMenu(Menu),
    /// Close any menu.
    CloseMenu,
    /// The search text changed.
    SearchEdited(String),
    /// The search field was asked to take the keyboard.
    SearchFocus,
    /// A search field took the keyboard: its name.
    SearchFocusTaken(String),
    /// No search field has the keyboard any more: the state stops naming one.
    SearchFocusLeft,
    /// The search finished: the query it was for, and what it found.
    SearchResults(String, Result<Vec<ItemRow>, String>),
    /// The PDF part of a search finished.
    PdfResults(
        String,
        Result<Vec<studyfrog_store::pdf_search::PdfHit>, String>,
    ),
    /// Clear the search.
    SearchClear,
    /// The user did something in the notification panel.
    Notify(crate::notify::NotifyMsg),
    /// The stored notifications were read.
    NotificationsLoaded(Result<Vec<crate::notify::Notification>, String>),
    /// The Exit button was pressed, or the question after it was answered.
    Quit(crate::quit_ui::QuitMsg),
    /// Back, Forward or a jump in the history.
    History(crate::history::HistoryMsg),
}

fn toggle_menu(state: &mut State, menu: Menu) {
    let opening = state.chrome.menu != Some(menu);
    state.chrome.menu = opening.then_some(menu);
}

fn search_edited(state: &mut State, text: String) -> Vec<Effect> {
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

fn search_results(state: &mut State, query: String, result: Result<Vec<ItemRow>, String>) {
    if query != state.chrome.search.trim() {
        return; // an answer to something typed since
    }
    match result {
        Ok(results) => state.chrome.results = results,
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("Search failed: {e}"),
            });
        }
    }
}

fn pdf_results(
    state: &mut State,
    query: String,
    result: Result<Vec<studyfrog_store::pdf_search::PdfHit>, String>,
) {
    if query == state.chrome.search.trim() {
        state.chrome.pdf_results = result.unwrap_or_default();
    }
}

/// Handle the chrome's messages. Its own changes are applied in place by [`apply`]; the messages
/// that call another module by value stay here.
pub fn update(state: State, msg: ChromeMsg) -> (State, Vec<Effect>) {
    match msg {
        ChromeMsg::SearchFocus | ChromeMsg::SearchFocusTaken(_) | ChromeMsg::SearchFocusLeft => {
            focus::update(state, msg)
        }
        ChromeMsg::Notify(m) => crate::notify::update(state, m),
        ChromeMsg::Quit(m) => crate::quit_ui::update(state, m),
        ChromeMsg::History(m) => crate::history::update(state, m),
        ChromeMsg::NotificationsLoaded(r) => crate::notify::loaded(state, r),
        _ => {
            let mut state = state;
            let fx = apply(&mut state, msg);
            (state, fx)
        }
    }
}

/// Applies the chrome's own messages to the state and returns their effects.
fn apply(state: &mut State, msg: ChromeMsg) -> Vec<Effect> {
    match msg {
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
