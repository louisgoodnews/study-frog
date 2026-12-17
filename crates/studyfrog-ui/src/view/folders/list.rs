//! Nautilus/Thunar-style Detailed List view for Folders (EPIC-074).
mod rest;
use rest::*;

use eframe::egui::{self, CornerRadius, RichText, Role, ScrollArea, Vec2, WidgetInfo};

use crate::folders_browse::{
    BrowseMsg, SortColumn, child_count, display_name, kind_label, visible_dir_entries,
};
use crate::folders_types::{FolderEntry, FoldersMsg, SortOrder};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::folders::grid::{draw_rename_box, effective_entries, visible_row_for};
use crate::view::folders::status::{format_modified, format_size};
use crate::view::folders::{icons, tree_menu};

/// Returns the sort arrow for a column header: an up arrow when sorted ascending, a down arrow when descending, and nothing when the column is not the sort key.
fn col_arrow(sort: SortOrder, col: SortColumn) -> &'static str {
    match (col, sort) {
        (SortColumn::Name, SortOrder::NameAsc)
        | (SortColumn::Kind, SortOrder::KindAsc)
        | (SortColumn::Size, SortOrder::SizeAsc)
        | (SortColumn::Modified, SortOrder::MtimeAsc) => " ^",
        (SortColumn::Name, SortOrder::NameDesc)
        | (SortColumn::Kind, SortOrder::KindDesc)
        | (SortColumn::Size, SortOrder::SizeDesc)
        | (SortColumn::Modified, SortOrder::MtimeDesc) => " v",
        _ => "",
    }
}

/// Draw the sortable multi-column Detailed List view.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let all = effective_entries(state);
    let items = visible_dir_entries(&all, &state.folders);
    let avail = ui.available_width().max(420.0);
    let kind_w = 96.0;
    let size_w = 96.0;
    let mod_w = 110.0;
    let star_w = 34.0;
    let name_w = (avail - kind_w - size_w - mod_w - star_w - 40.0).max(140.0);

    draw_header(state.folders.sort, [name_w, kind_w, size_w, mod_w], ui, out);
    ui.separator();

    if items.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui.weak("No entries to show in this folder.");
        });
        return;
    }

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for entry in &items {
                draw_row(state, entry, &all, [name_w, kind_w, size_w, mod_w], ui, out);
            }
        });
}

/// Draws the list header with the Name, Type, Size and Modified sort buttons, each showing its sort arrow.
fn draw_header(sort: SortOrder, widths: [f32; 4], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let pal = palette_of(ui);
    ui.horizontal(|ui| {
        for (idx, (title, col)) in [
            ("Name", SortColumn::Name),
            ("Type", SortColumn::Kind),
            ("Size", SortColumn::Size),
            ("Modified", SortColumn::Modified),
        ]
        .into_iter()
        .enumerate()
        {
            let label = format!("{title}{}", col_arrow(sort, col));
            let header = egui::Button::new(RichText::new(label).small().color(pal.text_weak)) // hover: from the caller
                .frame(false);
            let btn = ui
                .add_sized(Vec2::new(widths[idx], 24.0), header)
                .on_hover_text(format!("Sort by {title}."));
            btn.clone().widget_info(|| {
                WidgetInfo::labeled(Role::Button, true, format!("Sort by {title}"))
            });
            if btn.clicked() {
                out.push(Msg::Folders(FoldersMsg::Browse(
                    BrowseMsg::ToggleSortColumn(col),
                )));
            }
        }
    });
}
