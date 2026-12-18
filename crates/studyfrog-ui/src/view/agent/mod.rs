//! The assistant screen: tabs, the stacks it may read, and the connections.

use eframe::egui::{self, RichText};
use studyfrog_agent::provider::{PROTOCOLS, default_models, host_of, is_local, protocol_name};
use crate::agent_types::{AgentMsg, AgentTab, ConnForm, FormEdit};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::theme::style::style_of;
use crate::view::widgets::text_field;
pub(crate) mod ollama;
use crate::view::{agent_wiki, gradient_panel, home_hero, kit};

mod headline_height;
mod connections;
mod new_connection;

pub use headline_height::*;
pub(super) use connections::*;
pub(super) use new_connection::*;
