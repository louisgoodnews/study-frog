#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The assistant screen: update logic, views, and a whole wiki session and exam through the worker
//! with a fake model.

use studyfrog_ui::effect::EffectAssistant;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_agent::provider::{Protocol, Provider};
use studyfrog_service::agent::Connections;
use studyfrog_ui::agent_mcp_types::AgentEffect;
use studyfrog_ui::agent_types::{AgentMsg, FormEdit};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod a_wiki_request_needs_a_connection_stacks_and_permission_and_a_remote_one_asks_before_sending;
mod local;

use local::*;
