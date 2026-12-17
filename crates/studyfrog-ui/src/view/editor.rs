//! The item page: the title and the text areas in the main column, the details in a side column. It
//! is the same page for a note, a card, a question and a stack.
mod rest;
use rest::*;

use crate::msg::MsgEditor;

use eframe::egui::{self, RichText, TextEdit};

use crate::editor::{Editor, is_dirty};
use crate::image_ui::ImageTarget;
use crate::msg::{EditAction, Msg};
use crate::state::State;
use crate::theme::palette_of;
use crate::view::md_editor::{Mode, md_editor};
use crate::view::{gradient_panel, home_hero, item_details};
use studyfrog_md::doc::Doc;

/// The width of the side column of the editor, in points.
const SIDE_WIDTH: f32 = 300.0;
/// The height of the title's gradient panel, in points (EPIC-073, STORY-0234).
const HEADER_HEIGHT: f32 = 64.0;

/// The whole screen.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(e) = &state.editor else { return };
    studyfrog_logging::debug!("editor shown");
    let _timer = studyfrog_debugging::timed("ui", "editor draw");
    toolbar(e, ui, out);
    crate::view::extract_panel::panel(state, e, ui, out);
    ui.add_space(6.0);
    let p = palette_of(ui);
    let fill = crate::item_look::page_fill(&p, ui.visuals().dark_mode, e.form.color.as_deref());
    egui::Frame::new()
        .fill(fill.unwrap_or(egui::Color32::TRANSPARENT))
        .corner_radius(10)
        .inner_margin(if fill.is_some() { 10 } else { 0 })
        .show(ui, |ui| page(state, e, ui, out));
}

/// The two columns of the page.
fn page(state: &State, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let total = ui.available_width();
    let side = SIDE_WIDTH.min(total * 0.4);
    let height = ui.available_height();
    ui.horizontal_top(|ui| {
        let down = egui::Layout::top_down(egui::Align::Min);
        ui.allocate_ui_with_layout(egui::vec2(total - side - 12.0, height), down, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("main")
                .show(ui, |ui| main_column(e, ui, out));
        });
        ui.allocate_ui_with_layout(egui::vec2(side, height), down, |ui| {
            // The column is `side` wide: without this bound the row offers the rest of the window, and the
            // chips wrap past the window's edge (BUG-0056).
            ui.set_max_width(side);
            egui::ScrollArea::vertical()
                .id_salt("side")
                .show(ui, |ui| item_details::details(state, e, ui, out));
        });
    });
}

/// What the toolbar says about saving: nothing while everything is on disk.
fn status(e: &Editor, dirty: bool, ui: &mut egui::Ui) {
    if let Some(why) = &e.fail {
        let color = ui.visuals().error_fg_color;
        ui.label(RichText::new(format!("Not saved: {why}")).color(color));
    } else if e.saving.is_some() {
        ui.weak("saving…");
    } else if dirty {
        ui.weak("unsaved changes");
    }
}

/// The item's key as a badge with a button that copies it, so it can be pasted into notes and links.
/// The item's key, if it has one.
fn key_of(e: &Editor) -> Option<String> {
    studyfrog_md::extra::extra_value(&e.doc, studyfrog_core::item_key::KEY_FIELD)
}

/// The item's key as a pill, for the header.
fn key_pill(e: &Editor, ui: &mut egui::Ui) {
    if let Some(key) = key_of(e) {
        crate::view::kit::pill(ui, &key, palette_of(ui).accent);
    }
}

/// Draws the key of the editor's item as a pill with a Copy key button, when the item has a key.
pub(crate) fn key_badge(e: &Editor, ui: &mut egui::Ui) {
    let Some(key) = key_of(e) else {
        return;
    };
    crate::view::kit::pill(ui, &key, palette_of(ui).accent);
    let copy = ui
        .small_button("Copy key")
        .on_hover_text(format!("Copy {key}"));
    if copy.clicked() {
        ui.ctx().copy_text(key);
    }
}
