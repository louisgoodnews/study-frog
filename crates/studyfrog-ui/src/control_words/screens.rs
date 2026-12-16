//! The screen names of the words: each name a user or a script can type for a screen.

use crate::state::Screen;

/// The screen a word names, as the story and the sidebar call them.
pub fn screen_by_name(name: &str) -> Option<Screen> {
    Some(match name {
        "welcome" | "vaults" => Screen::Welcome,
        "home" => Screen::Home,
        "folders" => Screen::Folders,
        "items" | "library" | "stacks" => Screen::Library,
        "rehearse" | "rehearsal" => Screen::Rehearse,
        "calendar" => Screen::Calendar,
        "homework" => Screen::Homework,
        "board" => Screen::Board,
        "reports" => Screen::Reports,
        "diary" => Screen::Diary,
        "achievements" => Screen::Achievements,
        "graph" => Screen::Graph,
        "assistant" | "agent" => Screen::Agent,
        "prompts" => Screen::Prompts,
        "console" => Screen::Console,
        "settings" => Screen::Settings,
        "help" => Screen::Help,
        "canvas" => Screen::Canvas,
        "match" => Screen::Match,
        "classroom" => Screen::Classroom,
        _ => return None,
    })
}
