#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The assistant as an MCP client in the application: tool servers registered and discovered on the
//! Connections tab, and tool calls during an exam with a fake model and a fake local tool server
//! (a shell script): changing tools wait for "Allow", trusted read-only tools run at once.

use studyfrog_ui::effect::EffectAssistant;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::{run_to_idle, sample_vault, temp_dir};
use egui_kittest::kittest::Queryable;
use std::sync::Mutex;
use studyfrog_agent::provider::{HttpRequest, HttpResponse, Protocol, Provider};
use studyfrog_ui::agent_mcp_types::McpMsg;
use studyfrog_ui::agent_types::{AgentMsg, AgentTab};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_with_host};
use studyfrog_ui::host::Host;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod a_tool_server_is_registered_discovered_and_shown_on_the_connections_tab;
mod asked;
#[allow(unused_imports)]
use a_tool_server_is_registered_discovered_and_shown_on_the_connections_tab::*;

use asked::*;
