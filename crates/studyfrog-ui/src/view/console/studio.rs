//! The ScriptStudio editor band of the Console: the tab bar, the code and the FrogScript reference beside it.

use eframe::egui;

use super::{code, studio_tab_bar};
use crate::msg::Msg;
use crate::script_studio::active_tab;
use crate::state::State;

/// The share of the height the editor and the reference take; the output pane below keeps the rest.
const STUDIO_SHARE: f32 = 0.6;
/// The least height of the editor and reference band, so the editor still shows a few lines.
const STUDIO_MIN_HEIGHT: f32 = 260.0;
/// The reference's share of the width when it opens, and the width range it can be resized within.
const REFERENCE_SHARE: f32 = 0.38;
/// The least width the reference panel takes when it is resized.
const REFERENCE_MIN: f32 = 300.0;
/// The least width the editor keeps beside the reference.
const EDITOR_MIN: f32 = 300.0;

/// The editor, and the FrogScript reference beside it when it is open. The pair takes a share of the
/// height so the output pane below stays in the window. The reference is a resizable right panel and
/// the editor fills the rest of the width.
pub(in crate::view::console) fn studio_editor(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if !state.console.studio.wiki.open {
        editor_column(state, ui, out);
        return;
    }
    let width = ui.available_width();
    let height = (ui.available_height() * STUDIO_SHARE).max(STUDIO_MIN_HEIGHT);
    let band = egui::vec2(width, height);
    let rtl = crate::view::mirror::on(state);
    ui.allocate_ui_with_layout(band, egui::Layout::top_down(egui::Align::Min), |ui| {
        crate::view::mirror::end_panel("studio-reference", rtl)
            .default_size((width * REFERENCE_SHARE).max(REFERENCE_MIN))
            .size_range(REFERENCE_MIN..=(width - EDITOR_MIN).max(REFERENCE_MIN))
            .show(ui, |ui| {
                let mut mirrored = crate::view::mirror::child(ui, rtl);
                let ui = mirrored.as_mut().unwrap_or(ui);
                crate::view::studio_reference::draw(state, ui, out)
            });
        egui::CentralPanel::default().show(ui, |ui| editor_column(state, ui, out));
    });
}

/// The tab bar and the code editor of the active tab.
pub(in crate::view::console) fn editor_column(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let studio = &state.console.studio;
    studio_tab_bar(state, ui, out);
    ui.add_space(4.0);

    let mut code = active_tab(studio).map_or("", |t| &t.content).to_string();
    code::show(ui, &mut code, out);
}
