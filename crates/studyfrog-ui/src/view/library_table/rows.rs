//! The text cells of a table row: the title with its colour dot and drag handle, and the other values.

use eframe::egui::{self, Id, RichText, Role, WidgetInfo};
use studyfrog_service::library_rows::LibraryItem;

use crate::library_ui::{Column, cell};
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::msg::MsgBrowse;
use crate::state::{Selection, State};

use super::cells::paint_fill;

/// A dot in the item's colour before its title, named for screen readers.
fn color_dot(lang: &LangState, ui: &mut egui::Ui, item: &LibraryItem) {
    let Some((value, dot)) = item
        .color
        .as_deref()
        .and_then(|c| crate::item_look::swatch(c).map(|d| (c, d)))
    else {
        return;
    };
    let (rect, r) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 5.0, dot);
    let a11y = label_args(lang, "library-table-color-a11y", &[("color", value)]);
    r.widget_info(|| WidgetInfo::labeled(Role::Image, true, a11y.clone()));
}

/// The contents of one cell: the title link and drag handle, or a value in the list's weak colour.
pub(super) fn cell_content(
    state: &State,
    item: &LibraryItem,
    c: Column,
    colours: (Option<egui::Color32>, egui::Color32),
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let (fill, weak) = colours;
    paint_fill(ui, fill);
    let text = cell(&item.row, c);
    let lang = &state.lang;
    if c == Column::Title {
        color_dot(lang, ui, item);
        ui.dnd_drag_source(Id::unique(("library-item", item.uid)), item.uid, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .link(&text)
                    .on_hover_text(label(lang, "library-table-open-hint").into_owned())
                    .clicked()
                {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(item.uid)));
                }
                if let Selection::Stack(folder) = &state.browser.selection
                    && !item.row.stacks.iter().step_by(2).any(|s| s == folder)
                {
                    let inbox = label(lang, "library-table-inbox");
                    let from = item
                        .references
                        .iter()
                        .find(|r| r.primary)
                        .map_or(inbox.as_ref(), |r| r.title.as_str());
                    ui.weak(label_args(lang, "library-table-from", &[("from", from)]));
                }
            });
        });
    } else {
        // Numbers sit at the right edge, so their (tabular) digits line up.
        let numeric = matches!(c, Column::Reviews | Column::Familiarity);
        let layout = if numeric {
            crate::view::mirror::end(ui, egui::Align::Center)
        } else {
            egui::Layout::left_to_right(egui::Align::Center)
        };
        let label = ui
            .with_layout(layout, |ui| ui.label(RichText::new(text).color(weak)))
            .inner;
        if c == Column::Familiarity && item.references.len() > 1 {
            label.on_hover_text(studyfrog_service::fam_refs::per_stack(&item.references));
        }
    }
}
