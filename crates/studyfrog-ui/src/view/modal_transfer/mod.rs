//! The import and export dialog: pick the format and the scope, see the preview, choose what to do with duplicates, see the result.

use eframe::egui::{self, ComboBox, RichText, vec2};
use crate::library_ui::LibraryMsg;
use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::transfer_ui::{Format, Tab, TransferMsg};
use crate::view::widgets::text_field;
use crate::view::{gradient_panel, home_hero};

mod send;
mod export_tab;
mod transfer;

pub(super) use send::*;
pub(super) use export_tab::*;
pub use transfer::*;
