#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! `_stack.toml`: scan, index (view), library and polling.

#[path = "stack_config/edits.rs"]
mod edits;
#[path = "stack_config/flows.rs"]
mod flows;
#[path = "stack_config/helpers.rs"]
mod helpers;
#[path = "stack_config/removal.rs"]
mod removal;

mod common;
