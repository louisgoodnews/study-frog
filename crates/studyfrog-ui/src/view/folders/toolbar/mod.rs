//! Nautilus/Thunar-style header toolbar for the Folders view (EPIC-074).

use eframe::egui::{self, ComboBox, RichText, Role, TextEdit, WidgetInfo};
use crate::folders_browse::{BrowseMsg, FoldersViewMode, breadcrumbs};
use crate::folders_types::{FoldersMsg, SortOrder};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;

mod sort_label;
mod draw_nav_buttons;

pub use sort_label::*;
pub(super) use draw_nav_buttons::*;
