//! Nautilus/Thunar-style header toolbar for the Folders view (EPIC-074).
mod rest;
use rest::*;

use eframe::egui::{self, ComboBox, RichText, Role, TextEdit, WidgetInfo};

use crate::folders_browse::{BrowseMsg, FoldersViewMode, breadcrumbs};
use crate::folders_types::{FoldersMsg, SortOrder};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;

/// Returns the display name of a folder sort order.
fn sort_label(sort: SortOrder) -> &'static str {
    match sort {
        SortOrder::NameAsc => "Name (A to Z)",
        SortOrder::NameDesc => "Name (Z to A)",
        SortOrder::MtimeDesc => "Modified (newest)",
        SortOrder::MtimeAsc => "Modified (oldest)",
        SortOrder::KindAsc => "Type (A to Z)",
        SortOrder::KindDesc => "Type (Z to A)",
        SortOrder::SizeDesc => "Size (largest)",
        SortOrder::SizeAsc => "Size (smallest)",
    }
}

/// Draw the Nautilus-style navigation, breadcrumb, view-switcher and action toolbar.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let pal = palette_of(ui);
    let f = &state.folders;

    // Row 1: Navigation, Breadcrumb path bar, inline filter, and View Switcher
    ui.horizontal_wrapped(|ui| {
        draw_nav_buttons(f, ui, out);
        ui.separator();
        draw_breadcrumbs(&f.current_dir, pal.text_weak, ui, out);
        ui.separator();

        let mut query = f.filter.clone();
        let edit = ui.add(
            TextEdit::singleline(&mut query)
                .desired_width(140.0)
                .hint_text("Filter folder…"),
        );
        edit.clone()
            .widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Filter folder"));
        if edit.changed() {
            out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::SetFilter(
                query,
            ))));
        }

        ui.separator();
        draw_view_switcher(f.view_mode, ui, out);
    });

    ui.add_space(6.0);

    // Row 2: Create actions, Sort order, Folders-first, Starred filter, and Tree Expand/Collapse
    ui.horizontal_wrapped(|ui| {
        let note_btn = ui.button("+ Note").on_hover_text("Starts a new note.");
        note_btn
            .clone()
            .widget_info(|| WidgetInfo::labeled(Role::Button, true, "New note"));
        if note_btn.clicked() {
            out.push(Msg::Folders(FoldersMsg::StartNewNote));
        }

        let folder_btn = ui.button("+ Folder").on_hover_text("Makes a new folder.");
        folder_btn
            .clone()
            .widget_info(|| WidgetInfo::labeled(Role::Button, true, "New folder"));
        if folder_btn.clicked() {
            out.push(Msg::Folders(FoldersMsg::StartNewFolder));
        }

        ui.separator();
        draw_sort_combo(f.sort, ui, out);

        let ff_btn = ui
            .selectable_label(!f.folders_mixed, "Folders first")
            .on_hover_text("Keep folders before files.");
        ff_btn
            .clone()
            .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Folders first"));
        if ff_btn.clicked() {
            out.push(Msg::Folders(FoldersMsg::Browse(
                BrowseMsg::ToggleFoldersFirst,
            )));
        }

        let star_btn = ui
            .selectable_label(f.show_starred_only, "* Starred")
            .on_hover_text("Show only starred items.");
        star_btn
            .clone()
            .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Starred filter"));
        if star_btn.clicked() {
            out.push(Msg::Folders(FoldersMsg::Browse(
                BrowseMsg::ToggleStarredOnly,
            )));
        }

        if f.view_mode == FoldersViewMode::Tree {
            ui.separator();
            let expand_btn = ui.button("Expand").on_hover_text("Shows the hidden part.");
            expand_btn
                .clone()
                .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Expand all"));
            if expand_btn.clicked() {
                out.push(Msg::Folders(FoldersMsg::ExpandAll));
            }

            let collapse_btn = ui.button("Collapse").on_hover_text("Hides the detail.");
            collapse_btn
                .clone()
                .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Collapse all"));
            if collapse_btn.clicked() {
                out.push(Msg::Folders(FoldersMsg::CollapseAll));
            }
        }
    });
}
