//! The item page: the title and the text areas in the main column, the details in a side column. It
//! is the same page for a note, a card, a question and a stack.

use crate::msg::MsgEditor;
use eframe::egui::{self, RichText, TextEdit};
use crate::editor::{Editor, is_dirty};
use crate::image_ui::ImageTarget;
use crate::msg::{EditAction, Msg};
use crate::state::State;
use crate::theme::palette_of;
use crate::view::md_editor::{Mode, md_editor};
use crate::view::{gradient_panel, home_hero, item_details};
use studyfrog_md::doc::Doc;

mod side_width;
mod toolbar;
mod main_column;

pub use side_width::*;
pub(super) use toolbar::*;
pub(super) use main_column::*;
