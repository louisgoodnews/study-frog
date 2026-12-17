//! The top-bar search: the field, its matches, and Create and Import beside it.

use crate::msg::MsgBrowse;
use eframe::egui::{self, Align, Key, Layout, Rect, Role, TextEdit, WidgetInfo};
use studyfrog_core::plan::item_kind_name;
use crate::chrome::ChromeMsg;
use crate::library_ui::LibraryMsg;
use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::pdf_types::PdfMsg;
use crate::state::{Selection, State};
use crate::transfer_ui::{Tab, TransferMsg};
use crate::view::kit;
use crate::view::popup::{dismissed, popup};

mod search_results;
mod import_tip;

pub use search_results::*;
pub use import_tip::*;
