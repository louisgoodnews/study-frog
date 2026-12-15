#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Incremental reindex behaviour against a real temporary vault and an in-memory database.

#[path = "reindex/helpers.rs"]
mod helpers;
#[path = "reindex/index.rs"]
mod index;
#[path = "reindex/moves.rs"]
mod moves;
#[path = "reindex/recovery.rs"]
mod recovery;

mod common;
