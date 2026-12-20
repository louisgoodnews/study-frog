//! The sidebar: grouped screen navigation with visual breathing room.
use crate::msg::MsgVault;

use eframe::egui::{self, RichText};

use crate::msg::Msg;
use crate::state::{Screen, State};
use crate::theme::palette_of;
use crate::view::burger_menu;

/// A group of sidebar entries: an optional caption and the screens it lists, each with its label.
struct Group {
    caption: Option<&'static str>,
    screens: &'static [(Screen, &'static str)],
}

/// The sidebar groups in order: Study, Plan and Insight, each listing its screens.
const GROUPS: &[Group] = &[
    Group {
        caption: Some("Study"),
        screens: &[
            (Screen::Home, "Home"),
            (Screen::Folders, "Folders"),
            (Screen::Library, "Items"),
            (Screen::Rehearse, "Rehearse"),
            (Screen::Match, "Match"),
            (Screen::Classroom, "Classroom"),
        ],
    },
    Group {
        caption: Some("Plan"),
        screens: &[
            (Screen::Calendar, "Calendar"),
            (Screen::Homework, "Homework"),
            (Screen::Board, "Board"),
        ],
    },
    Group {
        caption: Some("Insight"),
        screens: &[
            (Screen::Reports, "Reports"),
            (Screen::Diary, "Diary"),
            (Screen::Achievements, "Achievements"),
            (Screen::Graph, "Graph"),
            (Screen::Canvas, "Canvas"),
        ],
    },
    Group {
        caption: None,
        screens: &[
            (Screen::Agent, "Assistant"),
            (Screen::Prompts, "Prompts"),
            (Screen::Console, "Console"),
            (Screen::Settings, "Settings"),
            (Screen::Help, "Help"),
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
    ui.add_space(4.0);
    for (i, group) in GROUPS.iter().enumerate() {
        if let Some(caption) = group.caption {
            if i > 0 {
                ui.add_space(8.0);
            }
            ui.label(
                RichText::new(caption)
                    .size(crate::typo::size(ui, crate::typo::Tier::Caption))
                    .strong()
                    .color(p.text_weak),
            );
            ui.add_space(2.0);
        } else {
            ui.add_space(10.0);
        }
        for &(screen, label) in group.screens {
            let width = ui.available_width();
            let button = egui::Button::selectable(state.screen == screen, label)
                .min_size(egui::vec2(width, 26.0));
            let hover = crate::view::tips::for_name(label);
            if ui.add(button).on_hover_text(hover).clicked() {
                out.push(Msg::Vault(MsgVault::Navigate(screen)));
            }
        }
    }
}
