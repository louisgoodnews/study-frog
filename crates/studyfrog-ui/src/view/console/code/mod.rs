//! The ScriptStudio text box (STORY-0150): FrogScript coloured as it is typed, the bracket matching the cursor marked,
//! the first error's line underlined and named, and the names that complete the word before the cursor offered. Tab
//! accepts the highlighted name, Up and Down move the highlight, Esc hides the list until the word changes, and the
//! cursor goes to the end of an inserted name. The pieces are worked out by `studyfrog_script::editor`; this draws them.

use eframe::egui::{self, Key, Modifiers, TextStyle, text::CCursor, text_selection::CCursorRange};
use studyfrog_script::editor::{completions, error_of, step, with_completion, word_at};
mod layout;
use self::layout::layout;
use crate::console_ui::ConsoleMsg;
use crate::msg::Msg;
use crate::theme::palette_of;

mod completion_row;
mod cursorat;

pub(super) use completion_row::*;
pub use cursorat::*;
