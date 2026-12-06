//! The screens the floating burger menu lists, each with a short description.

use crate::state::Screen;

/// The screens the quick-navigation menu lists, with their titles and descriptions.
pub(super) const SCREENS: &[(Screen, &str, &str)] = &[
    (Screen::Home, "Home", "Overview & daily queues"),
    (Screen::Library, "Library", "All cards, notes & questions"),
    (Screen::Folders, "Folders", "Vault hierarchy & items"),
    (
        Screen::Rehearse,
        "Rehearse",
        "Active spaced-repetition recall",
    ),
    (
        Screen::Calendar,
        "Calendar",
        "Multi-view schedule & timetable",
    ),
    (Screen::Homework, "Homework", "Assignments with due dates"),
    (Screen::Board, "Board", "Kanban study workflow"),
    (Screen::Reports, "Reports", "Analytics & memory retention"),
    (
        Screen::Prompts,
        "Prompts",
        "Interactive AI content templates",
    ),
    (Screen::Diary, "Diary", "Metacognitive study journal"),
    (Screen::Pdf, "PDF", "Document reader & extracts"),
    (
        Screen::Console,
        "Console",
        "ScriptStudio & FrogScript workbench",
    ),
    (
        Screen::Achievements,
        "Achievements",
        "Progression & milestones",
    ),
    (Screen::Settings, "Settings", "Preferences & appearance"),
    (Screen::Help, "Help", "Documentation & guides"),
];
