//! The sidebar: grouped screen navigation with visual breathing room.
use crate::msg::MsgVault;

use eframe::egui::{self, RichText};

use crate::model::ui_language::label as lang_label;
use crate::msg::Msg;
use crate::state::{Screen, State};
use crate::theme::palette_of;
use crate::view::burger_menu;

/// A group of sidebar entries: an optional caption key and `(screen, english_name, i18n_key)`.
struct Group {
    caption_key: Option<&'static str>,
    screens: &'static [(Screen, &'static str, &'static str)],
}

/// The sidebar groups in order: Study, Plan and Insight, each listing its screens.
const GROUPS: &[Group] = &[
    Group {
        caption_key: Some("shell-sidebar-group-study"),
        screens: &[
            (Screen::Home, "Home", "shell-burger-home-title"),
            (Screen::Folders, "Folders", "shell-burger-folders-title"),
            (Screen::Library, "Items", "shell-sidebar-items"),
            (Screen::Rehearse, "Rehearse", "shell-burger-rehearse-title"),
            (Screen::Match, "Match", "setup-mode-match"),
            (
                Screen::Classroom,
                "Classroom",
                "ui-agent-classroom-headline",
            ),
        ],
    },
    Group {
        caption_key: Some("shell-sidebar-group-plan"),
        screens: &[
            (Screen::Calendar, "Calendar", "shell-burger-calendar-title"),
            (Screen::Homework, "Homework", "shell-burger-homework-title"),
            (Screen::Board, "Board", "shell-burger-board-title"),
        ],
    },
    Group {
        caption_key: Some("shell-sidebar-group-insight"),
        screens: &[
            (Screen::Reports, "Reports", "shell-burger-reports-title"),
            (Screen::Diary, "Diary", "shell-burger-diary-title"),
            (
                Screen::Achievements,
                "Achievements",
                "shell-burger-achievements-title",
            ),
            (Screen::Graph, "Graph", "shell-screen-graph"),
            (Screen::Canvas, "Canvas", "ui-editor-learn-canvas-heading"),
        ],
    },
    Group {
        caption_key: None,
        screens: &[
            (Screen::Agent, "Assistant", "ui-agent-headline"),
            (Screen::Prompts, "Prompts", "shell-burger-prompts-title"),
            (Screen::Console, "Console", "shell-burger-console-title"),
            (Screen::Settings, "Settings", "shell-burger-settings-title"),
            (Screen::Help, "Help", "shell-burger-help-title"),
        ],
    },
];

/// The screen list on the left, shown while a vault is open and the sidebar is not folded away.
/// Gap between the rows of the list (points). Tighter than the app-wide gap so that all eight
/// navigation items fit in the window the picture is checked at (1536 by 832 points).
const ROW_GAP: f32 = 4.0;
/// Space kept between the list and the floating menu button (points).
const GAP_ABOVE_BUTTON: f32 = 4.0;

/// Draws the sidebar with the screen groups when a vault is open and the sidebar is not hidden.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if state.vault.is_none() || state.chrome.sidebar_hidden {
        return;
    }
    let rtl = crate::view::mirror::on(state);
    crate::view::mirror::start_panel("sidebar", rtl)
        .resizable(false)
        .exact_size(150.0)
        .show(ui, |ui| {
            let mut mirrored = crate::view::mirror::child(ui, rtl);
            let ui = mirrored.as_mut().unwrap_or(ui);
            ui.spacing_mut().item_spacing.y = ROW_GAP;
            // The list stops above the floating menu button, which sits over the bottom corner of the
            // window. The bottom is measured from the window, the same way the button is placed.
            let window_bottom = ui.ctx().content_rect().max.y;
            let button_top = window_bottom - burger_menu::BUTTON_ROOM;
            let bottom = ui.max_rect().bottom().min(button_top - GAP_ABOVE_BUTTON);
            let height = (bottom - ui.cursor().top()).max(0.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height(height)
                .show(ui, |ui| groups(state, ui, out));
        });
}

/// The groups of screens; scrolls when the window is too low for all of them.
fn groups(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let lang = &state.lang;
    ui.add_space(4.0);
    for (i, group) in GROUPS.iter().enumerate() {
        if let Some(caption_key) = group.caption_key {
            if i > 0 {
                ui.add_space(8.0);
            }
            ui.label(
                RichText::new(lang_label(lang, caption_key))
                    .size(crate::typo::size(ui, crate::typo::Tier::Caption))
                    .strong()
                    .color(p.text_weak),
            );
            ui.add_space(2.0);
        } else {
            ui.add_space(10.0);
        }
        for &(screen, en_name, key) in group.screens {
            let width = ui.available_width();
            let text = lang_label(lang, key);
            let button = egui::Button::selectable(state.screen == screen, text.as_ref())
                .min_size(egui::vec2(width, 26.0));
            let hover = crate::view::tips::for_name(en_name);
            if ui.add(button).on_hover_text(hover).clicked() {
                out.push(Msg::Vault(MsgVault::Navigate(screen)));
            }
        }
    }
}
