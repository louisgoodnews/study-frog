//! The Create dialog, after Jira's: the stack and the type in the top left corner, a large title, the description
//! and the other text as Markdown editors, then the fields. The dialog can be widened by dragging its grip or with
//! the Enlarge button, and every editor can be made taller by dragging its lower edge.

use eframe::egui::{self, Align, ComboBox, Layout, RichText, Role, TextEdit, WidgetInfo};
use studyfrog_core::event::Difficulty;
use studyfrog_core::priority::Priority;
use studyfrog_service::create_more::NewKind;
use crate::image_ui::ImageTarget;
use crate::modal::{CreateForm, Field, ModalMsg};
use crate::msg::Msg;
use crate::state::State;
use crate::view::choice_body::AnswerType;
use crate::view::md_editor::{Mode, md_editor};
use crate::view::widgets::text_field;
use crate::view::{gradient_panel, kit, modal_answer_row, modal_fields};

mod kinds;
mod card_editor;

pub(super) use kinds::*;
pub use card_editor::*;
