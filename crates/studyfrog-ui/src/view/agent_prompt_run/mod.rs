//! "Run a prompt with the assistant": choose a prompt and a file, see what will be sent, press Send, read the answer
//! and import it. Nothing is sent before Send, and not to a remote connection that was not allowed.

use eframe::egui::{self, ComboBox, RichText};
use studyfrog_service::prompts::{PROMPTS, prompt_of};
use crate::msg::Msg;
use crate::prompt_run::{PromptRun, PromptRunMsg, local};
use crate::prompts_ui::PromptsMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::widgets::text_field;

mod send;
mod answer;
mod ask;
mod graph;

pub(super) use send::*;
pub use answer::*;
pub(super) use ask::*;
