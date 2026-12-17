//! Nautilus-style responsive Icon Grid view for Folders (EPIC-074).
mod rest;
pub(crate) use rest::*;

use eframe::egui::{
    self, CornerRadius, Key, RichText, Role, ScrollArea, Stroke, TextEdit, Vec2, WidgetInfo,
};

use crate::folders_browse::{BrowseMsg, child_count, display_name, visible_dir_entries};
use crate::folders_tree::entries_from_vault;
use crate::folders_types::{FolderEntry, FoldersMsg, VisibleRow};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::folders::{icons, tree_menu};

/// The width of a folder tile in the grid, in points.
const TILE_W: f32 = 128.0;
/// The height of a folder tile in the grid, in points.
const TILE_H: f32 = 116.0;
/// The space between folder tiles in the grid, in points.
const GAP: f32 = 10.0;

/// Returns the folder entries to show: the saved list, or the entries built from the vault while that list is empty.
pub(super) fn effective_entries(state: &State) -> Vec<FolderEntry> {
    if state.folders.entries.is_empty()
        && let Some(v) = &state.vault
    {
        return entries_from_vault(v, &state.library.items);
    }
    state.folders.entries.clone()
}

/// Draw the responsive Icon Grid for the active directory.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let all = effective_entries(state);
    let items = visible_dir_entries(&all, &state.folders);

    if items.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(48.0);
            let msg = if state.folders.show_starred_only {
                "No starred items yet."
            } else if !state.folders.filter.trim().is_empty() {
                "No items match this filter."
            } else {
                "This folder is empty. Use + Folder or + Note to add something."
            };
            ui.weak(msg);
        });
        return;
    }

    let avail = ui.available_width().max(TILE_W);
    let cols = ((avail + GAP) / (TILE_W + GAP)).floor().max(1.0) as usize;

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for chunk in items.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    for entry in chunk {
                        draw_tile(state, entry, &all, ui, out);
                    }
                });
                ui.add_space(GAP);
            }
        });
}
