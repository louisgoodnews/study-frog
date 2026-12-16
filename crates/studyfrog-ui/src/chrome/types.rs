//! The chrome's state and its messages: the open menu, the search, the notifications and the quit flag.
use studyfrog_store::overview::ItemRow;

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
