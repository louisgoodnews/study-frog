//! The two working parts of the assistant screen: proposals for the vault and exams.

use crate::msg::MsgVault;
use eframe::egui::{self, RichText};
use studyfrog_agent::provider::{host_of, is_local};
use crate::agent_types::{AgentMsg, AgentState, Pending, selected_provider};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;
use crate::view::widgets::text_field;

mod send;
mod review;

pub use send::*;
pub(super) use review::*;
