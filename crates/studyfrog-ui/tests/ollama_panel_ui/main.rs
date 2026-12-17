#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The local-model setup panel on the Connections tab (STORY-0206): the audit and status shown,
//! the check and the test buttons asking the worker, and the local model saved after the test.

#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_agent::provider::Protocol;
use studyfrog_service::agent::Connections;
use studyfrog_service::ollama::audit_types::{Audit, CpuInfo, Os};
use studyfrog_service::ollama::catalog::builtin_catalog;
use studyfrog_service::ollama::client::{Installed, OllamaState, status_of};
use studyfrog_service::ollama::fit::rank;
use studyfrog_service::ollama::guide::steps;
use studyfrog_ui::agent_mcp_types::AgentEffect;
use studyfrog_ui::agent_types::AgentMsg;
use studyfrog_ui::agent_types::ollama::{LOCAL_NAME, OllamaMsg, Snapshot};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod a_passed_test_saves_the_model_as_the_local_one;
mod gb;

use gb::*;
