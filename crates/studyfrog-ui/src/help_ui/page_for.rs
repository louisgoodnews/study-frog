//! The help page that matches the screen the user is on.

use super::FIRST_PAGE;
use crate::state::{Screen, Selection, State};

/// The supplied page that explains `screen` (the stack page while a stack is open in the library).
pub fn page_for(state: &State) -> &'static str {
    match state.screen {
        Screen::Welcome | Screen::Help => FIRST_PAGE,
        Screen::Home => "home",
        Screen::Folders => "library",
        Screen::Library if matches!(state.browser.selection, Selection::Stack(_)) => "stack-page",
        Screen::Library => "library",
        Screen::Rehearse => "rehearse",
        Screen::Settings => "settings",
        Screen::Editor => "item-page",
        Screen::Graph => "graph",
        Screen::Calendar => "calendar",
        Screen::Board => "board",
        Screen::Achievements => "achievements",
        Screen::Reports => "reports",
        Screen::Diary => "reports",
        Screen::Homework => "calendar",
        Screen::Agent => "assistant",
        Screen::Prompts => "assistant",
        Screen::Console => "scripting",
        Screen::Pdf => "pdf",
        Screen::Canvas => "graph",
        Screen::Match => "rehearse",
        Screen::Classroom => "rehearse",
    }
}
