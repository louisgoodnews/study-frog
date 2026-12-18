#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Model Context Protocol server on a real vault: a whole session, the search and that nothing changes.

#[path = "../common/mod.rs"]
mod common;
#[path = "../mcp_common/mod.rs"]
mod mcp_common;
use mcp_common::*;

mod a_whole_session_initializes_lists_searches_and_reads;
mod items_and_stacks_are_read_by_id_and_bad_ids_are_refused;
