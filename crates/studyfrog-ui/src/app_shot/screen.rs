//! The screen names of `--screen`, mapped to the screens they open.

use crate::state::Screen;

/// The screen a plain `--screen` name opens, or `None` when the name is not one of the plain screens.
pub(in crate::app_shot) fn screen_named(name: &str) -> Option<Screen> {
    Some(match name {
        "home" => Screen::Home,
        "library" => Screen::Library,
        "rehearse" => Screen::Rehearse,
        "settings" => Screen::Settings,
        "help" => Screen::Help,
        "calendar" => Screen::Calendar,
        "homework" => Screen::Homework,
        "board" => Screen::Board,
        "reports" => Screen::Reports,
        "diary" => Screen::Diary,
        "agent" => Screen::Agent,
        "prompts" => Screen::Prompts,
        "console" => Screen::Console,
        "achievements" => Screen::Achievements,
        "graph" => Screen::Graph,
        "canvas" => Screen::Canvas,
        "match" => Screen::Match,
        "classroom" => Screen::Classroom,
        "folders" => Screen::Folders,
        "run" | "run-answer" | "run-long" | "learn-editor" => Screen::Rehearse,
        "script-jobs" | "studio-code" => Screen::Console,
        _ => return None,
    })
}
