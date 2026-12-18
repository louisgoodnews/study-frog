//! Nautilus-style responsive Icon Grid view for Folders (EPIC-074).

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

mod tile_w;
mod draw_tile;

pub use tile_w::*;
pub(super) use draw_tile::*;
