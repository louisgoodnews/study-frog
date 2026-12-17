//! Nautilus/Thunar-style Detailed List view for Folders (EPIC-074).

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

mod col_arrow;
mod draw_row;

pub use col_arrow::*;
pub(super) use draw_row::*;
