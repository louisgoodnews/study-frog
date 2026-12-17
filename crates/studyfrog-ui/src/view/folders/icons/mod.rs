//! Vector-drawn Nautilus/Thunar-style icons for the Folders view (EPIC-074).

use eframe::egui::{self, Align2, CornerRadius, FontId, Pos2, Rect, Stroke, Vec2, pos2};
use crate::folders_types::{EntryKind, FolderEntry};
use crate::theme::{Palette, palette_of};

mod paint_entry_icon;
mod paint_file;

pub use paint_entry_icon::*;
pub(super) use paint_file::*;
