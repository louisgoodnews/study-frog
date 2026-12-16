//! List items of the preview: each item's marker, checkbox or number, beside its blocks.
use eframe::egui::{self, Align, Layout, vec2};
use studyfrog_md::blocks::ListItem;

use super::draw_all;
use crate::msg::Msg;
use crate::typo;
use crate::view::preview_rich as rich;

/// The marker of a list item: its own marker when it has one, else its number or a bullet.
pub(super) fn marker(item: &ListItem, ordered: bool, start: u64, index: usize) -> String {
    if let Some(m) = &item.marker {
        return m.clone();
    }
    if ordered {
        format!("{}.", start + index as u64)
    } else {
        "•".to_owned()
    }
}

/// One list item: the marker or checkbox in a row beside the item's blocks.
pub(super) fn list_item(
    ui: &mut egui::Ui,
    item: &ListItem,
    marker: String,
    (out, toc): (&mut Vec<Msg>, &[rich::Heading]),
) {
    ui.horizontal_top(|ui| {
        let mark = match item.checked {
            Some(true) => "[x]".to_owned(),
            Some(false) => "[ ]".to_owned(),
            None => marker,
        };
        // A paragraph's first line sits in a row at least as tall as a button, with its text in the middle of
        // it; the marker gets a row of the same height so that it is level with that line.
        let row = vec2(
            ui.spacing().interact_size.x.min(28.0),
            typo::line_height(typo::body_size(ui)),
        );
        ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
            ui.label(mark);
        });
        ui.vertical(|ui| draw_all(ui, &item.blocks, out, toc));
    });
}
