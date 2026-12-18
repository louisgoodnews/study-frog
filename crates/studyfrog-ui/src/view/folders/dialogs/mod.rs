//! Dialogs and popovers for the Folders view.

use eframe::egui::{self, Key, Role, TextEdit, WidgetInfo, Window};
use crate::folders_types::FoldersMsg;
use crate::msg::Msg;
use crate::state::State;

mod draw;
mod draw_move_picker;

pub use draw::*;
pub(super) use draw_move_picker::*;
