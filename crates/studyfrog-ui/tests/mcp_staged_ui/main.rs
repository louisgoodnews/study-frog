#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! What AI clients staged over MCP shows on the assistant's "Work the vault" tab, is reviewed and
//! applied like the assistant's own proposals, and their structural changes can be undone there.

use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
#[path = "../mcp_common/mod.rs"]
mod mcp_common;
use common::{run_to_idle, sample_vault as vault_of};
use egui_kittest::kittest::Queryable;
use mcp_common::*;
use studyfrog_ui::agent_mcp_types::McpMsg;
use studyfrog_ui::agent_types::{AgentMsg, AgentTab};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod a_change_by_an_ai_tool_is_undone_from_the_assistant;
mod opened;
#[allow(unused_imports)]
use a_change_by_an_ai_tool_is_undone_from_the_assistant::*;

use opened::*;
