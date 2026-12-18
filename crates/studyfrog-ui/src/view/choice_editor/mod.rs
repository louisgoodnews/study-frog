//! The option list of a choice question in the item editor (STORY-0224). It is a view of the Markdown prompt: each
//! change is written back through the editor's field save, and the answer type through the front matter. A change
//! that would leave the options disagreeing with the answer type is refused, and the editor says so.

use eframe::egui::{self, RichText, TextEdit};
use crate::editor::Editor;
use crate::msg::{EditAction, Msg, MsgEditor};
use crate::theme::palette_of;
use crate::view::choice_body::{
    AnswerType, Row, agrees, answer_type_label, block_of, open_text_body, refusal, render, rows_of,
};

mod act;
mod apply;

pub(super) use act::*;
pub use apply::*;
