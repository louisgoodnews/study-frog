use super::*;
use crate::model::ui_language::{label as lang_label, label_args as lang_label_args};

#[path = "titles.rs"]
mod titles;
pub use titles::{localized_screen_title, screen_title, screen_title_key};

/// Most places kept; the oldest go first.
pub const MAX: usize = 50;

/// A place the user can return to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// A screen (not one of the two below).
    Screen(Screen),
    /// A stack's page, by folder.
    Stack(String),
    /// An item open in the editor.
    Item(Uid),
}

/// The visited places, oldest first, and which one the user is at.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct History {
    /// The places.
    pub entries: Vec<Place>,
    /// The index of the current place.
    pub at: usize,
    /// The place a Back, Forward or jump is going to: arriving there is not a new visit.
    pub skip: Option<Place>,
    /// The vault these places belong to.
    pub vault: Option<String>,
    /// Titles of the items visited, newest last.
    pub titles: Vec<(Uid, String)>,
}

/// What the user did with the history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryMsg {
    /// Go to the place before the current one.
    Back,
    /// Go to the place after the current one.
    Forward,
    /// Go to the place at this index.
    Go(usize),
}

/// Where the user is now, if it is somewhere that can be returned to.
pub fn place_of(state: &State) -> Option<Place> {
    match state.screen {
        Screen::Welcome | Screen::Pdf => None,
        Screen::Editor => state.editor.as_ref().map(|e| Place::Item(e.uid)),
        Screen::Library => match &state.browser.selection {
            Selection::Stack(folder) => Some(Place::Stack(folder.clone())),
            _ => Some(Place::Screen(Screen::Library)),
        },
        other => Some(Place::Screen(other)),
    }
}

/// The words for a place in the list.
pub fn label(state: &State, place: &Place) -> String {
    let lang = &state.lang;
    match place {
        Place::Screen(s) => localized_screen_title(lang, *s).into_owned(),
        Place::Stack(folder) => {
            let title = state
                .vault
                .as_ref()
                .and_then(|v| v.overview.stacks.iter().find(|s| &s.folder == folder))
                .map_or(folder.as_str(), |s| s.title.as_str());
            lang_label_args(lang, "ui-agent-wiki-stack", &[("title", title)])
        }
        Place::Item(uid) => {
            let known = state.history.titles.iter().rev().find(|(u, _)| u == uid);
            let untitled = lang_label(lang, "ui-misc-untitled");
            let title = known.map_or(untitled.as_ref(), |(_, t)| t.as_str());
            lang_label_args(lang, "ui-pdf-export-target-item", &[("title", title)])
        }
    }
}

/// Whether there is a place before the current one.
pub fn can_back(h: &History) -> bool {
    h.at > 0 && h.at < h.entries.len()
}

/// Whether there is a place after the current one.
pub fn can_forward(h: &History) -> bool {
    h.at + 1 < h.entries.len()
}

/// Remembers the title of the open item in the place history, keeping only the most recent titles.
pub(in super::super) fn note_title(state: &mut State, place: &Place) {
    let (Place::Item(uid), Some(e)) = (place, state.editor.as_ref()) else {
        return;
    };
    let title = e.original.title.clone();
    let titles = &mut state.history.titles;
    titles.retain(|(u, _)| u != uid);
    titles.push((*uid, title));
    let extra = titles.len().saturating_sub(MAX);
    titles.drain(..extra);
}
