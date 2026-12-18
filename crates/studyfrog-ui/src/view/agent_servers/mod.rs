//! The assistant's external tool servers on the Connections tab (STORY-0121): each registered
//! server with its switches and what it offers, and the form for a new one.

use eframe::egui::{self, RichText};
use studyfrog_agent::mcp_client::{Discovered, McpServer, McpTransport, server_is_local};
use studyfrog_agent::provider::host_of;
use crate::agent_mcp_types::McpMsg;
use crate::agent_types::AgentMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;
use crate::view::widgets::text_field;

mod send;
mod approval;

pub use send::*;
pub use approval::*;
