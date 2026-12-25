//! The cells of a table row that are not text: the selection boxes, and the tint that marks a row's colour.

use eframe::egui::{self, Role, WidgetInfo};
use studyfrog_service::library_rows::LibraryItem;

use crate::library_bulk::BulkMsg;
use crate::library_ui::LibraryMsg;
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;

use super::send;

/// A check box that reports its new value when it changes; `name` is what a screen reader announces.
fn tick(ui: &mut egui::Ui, on: bool, name: String) -> Option<bool> {
    let mut value = on;
    let r = ui.add(egui::Checkbox::without_text(&mut value));
    r.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, on, name.clone()));
    r.changed().then_some(value)
}

/// The header's box that selects every shown row, or clears them all.
pub(super) fn select_all_box(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lib = &state.library;
    let all = !lib.shown.is_empty() && lib.selected.len() >= lib.shown.len();
    let name = label(&state.lang, "library-table-select-all-a11y").into_owned();
    if let Some(on) = tick(ui, all, name) {
        send(out, LibraryMsg::Bulk(BulkMsg::SelectAll(on)));
    }
}

/// The check box of one row, which selects or clears that item.
pub(super) fn row_box(state: &State, item: &LibraryItem, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let on = state.library.selected.contains(&item.uid);
    let name = label_args(
        &state.lang,
        "library-table-select-row-a11y",
        &[("title", &item.row.title)],
    );
    if let Some(v) = tick(ui, on, name) {
        send(out, LibraryMsg::Bulk(BulkMsg::Select(item.uid, v)));
    }
}

/// The row's tint from the item's colour (STORY-0097), readable with the list's text.
pub(super) fn row_fill(
    item: &LibraryItem,
    p: &crate::theme::Palette,
    dark: bool,
) -> Option<egui::Color32> {
    let texts = [p.text, p.text_weak, p.accent];
    let hc = crate::item_look::is_high_contrast(p);
    crate::item_look::item_surface(p.surface, &texts, item.color.as_deref(), dark, hc)
}

/// Paints the row's tint behind a cell, a little wider than the cell so the tint has no gaps.
pub(super) fn paint_fill(ui: &egui::Ui, fill: Option<egui::Color32>) {
    if let Some(f) = fill {
        ui.painter()
            .rect_filled(ui.max_rect().expand2(egui::vec2(4.0, 1.0)), 0.0, f);
    }
}
