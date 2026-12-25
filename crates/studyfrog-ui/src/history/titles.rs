use std::borrow::Cow;

use crate::model::ui_language::{LangState, label};
use crate::state::Screen;

/// The i18n key of a screen's title.
pub fn screen_title_key(screen: Screen) -> &'static str {
    match screen {
        Screen::Welcome => "shell-screen-welcome",
        Screen::Home => "shell-burger-home-title",
        Screen::Folders => "shell-burger-folders-title",
        Screen::Agent => "ui-agent-headline",
        Screen::Library => "shell-burger-library-title",
        Screen::Rehearse => "shell-burger-rehearse-title",
        Screen::Settings => "shell-burger-settings-title",
        Screen::Editor => "ui-items-roadmap-kind-item",
        Screen::Graph => "shell-screen-graph",
        Screen::Calendar => "shell-burger-calendar-title",
        Screen::Board => "shell-burger-board-title",
        Screen::Achievements => "shell-burger-achievements-title",
        Screen::Reports => "shell-burger-reports-title",
        Screen::Diary => "shell-burger-diary-title",
        Screen::Homework => "shell-burger-homework-title",
        Screen::Prompts => "shell-burger-prompts-title",
        Screen::Console => "shell-burger-console-title",
        Screen::Pdf => "shell-burger-pdf-title",
        Screen::Help => "shell-burger-help-title",
        Screen::Canvas => "ui-editor-learn-canvas-heading",
        Screen::Match => "setup-mode-match",
        Screen::Classroom => "ui-agent-classroom-headline",
    }
}

/// The localized name of a screen as the sidebar and the history show it.
pub fn localized_screen_title<'a>(lang: &'a LangState, screen: Screen) -> Cow<'a, str> {
    label(lang, screen_title_key(screen))
}

/// The name of a screen as the sidebar and the history show it.
pub fn screen_title(screen: Screen) -> &'static str {
    match screen {
        Screen::Welcome => "Vault chooser",
        Screen::Home => "Home",
        Screen::Folders => "Folders",
        Screen::Agent => "Assistant",
        Screen::Library => "Library",
        Screen::Rehearse => "Rehearse",
        Screen::Settings => "Settings",
        Screen::Editor => "Item",
        Screen::Graph => "Graph",
        Screen::Calendar => "Calendar",
        Screen::Board => "Board",
        Screen::Achievements => "Achievements",
        Screen::Reports => "Reports",
        Screen::Diary => "Diary",
        Screen::Homework => "Homework",
        Screen::Prompts => "Prompts",
        Screen::Console => "Console",
        Screen::Pdf => "PDF",
        Screen::Help => "Help",
        Screen::Canvas => "Canvas",
        Screen::Match => "Match",
        Screen::Classroom => "Classroom",
    }
}
