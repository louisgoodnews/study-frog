#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Whole headless control sessions over in-memory streams, against a real vault and database.

#[path = "../common/mod.rs"]
mod common;
#[path = "../control_common/mod.rs"]
mod control_common;
use control_common::*;

mod a;
mod exports_imports_and_failures_answer_with_their_outcome;
