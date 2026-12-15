#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Schema and migration tests.

#[path = "migrate/constraints.rs"]
mod constraints;
#[path = "migrate/fresh.rs"]
mod fresh;
#[path = "migrate/helpers.rs"]
mod helpers;
#[path = "migrate/upgrades.rs"]
mod upgrades;

mod common;
