//! The column headings of the table: each column's width, its sort arrow and the button that sorts by it.

use eframe::egui::{self, RichText, Role, WidgetInfo};
use studyfrog_core::query::Order;

use crate::library_ui::{Column, LibraryMsg, column_field, column_label};
use crate::msg::Msg;
use crate::state::State;

use super::send;

/// The width of a column in points: titles are wide, paths and lists medium, the rest narrow.
pub(super) fn width(c: Column) -> f32 {
    match c {
        Column::Title => 460.0,
        Column::Path | Column::Stack | Column::AlsoIn | Column::Subjects | Column::Tags => 180.0,
        Column::Type | Column::Reviews => 80.0,
        _ => 110.0,
    }
}

/// The font has no arrow glyphs, so the direction is a plain letter: `^` ascending, `v` descending.
fn arrow(sort: &[Order], c: Column) -> &'static str {
    match column_field(c).and_then(|f| sort.iter().find(|o| o.field == f)) {
        Some(o) if o.descending => " v",
        Some(_) => " ^",
        None => "",
    }
}

/// The heading of one column: a sort button for a sortable column, a plain label otherwise.
pub(super) fn heading(state: &State, ui: &mut egui::Ui, c: Column, out: &mut Vec<Msg>) {
    let label = format!("{}{}", column_label(c), arrow(&state.library.sort, c));
    if column_field(c).is_none() {
        ui.label(RichText::new(label).strong());
        return;
    }
    let r = ui
        .add(egui::Button::new(RichText::new(label).strong()).frame(false))
        .on_hover_text("Sorts the list by this column.");
    let state_word = match arrow(&state.library.sort, c) {
        " ^" => ", sorted ascending",
        " v" => ", sorted descending",
        _ => "",
    };
    let name = format!("Sort by {}{state_word}", column_label(c));
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, name.clone()));
    if r.clicked() {
        send(out, LibraryMsg::Sort(c, ui.input(|i| i.modifiers.shift)));
    }
}
