//! The dialogs: create an item (see `modal_create`), import, and choose the vault.

use crate::msg::MsgEditor;
use crate::msg::MsgVault;
use eframe::egui::{self, Align, Layout, RichText};
use crate::modal::{Modal, ModalMsg};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::icons::{Glyph, icon_button};
use crate::view::widgets::text_field;

mod width;
mod delete_item_dialog;

pub use width::*;
pub(super) use delete_item_dialog::*;
