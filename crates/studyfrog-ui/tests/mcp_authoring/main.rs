#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The MCP authoring tools: they stage by default, write only when allowed, and what they staged is
//! applied by the same service as the assistant's proposals.

#[path = "../common/mod.rs"]
mod common;
#[path = "../mcp_common/mod.rs"]
mod mcp_common;
use mcp_common::*;
use studyfrog_service::agent_vault::apply_changes;
use studyfrog_service::create::IdSource;
use studyfrog_service::mcp_staging::{list_staged, remove_staged};

mod allow_write;
mod diary_entries_and_sessions_are_staged_and_then_applied;
#[allow(unused_imports)]
use diary_entries_and_sessions_are_staged_and_then_applied::*;

use allow_write::*;
