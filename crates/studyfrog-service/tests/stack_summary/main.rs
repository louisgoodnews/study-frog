#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Summary of a stack and changing a stack's status.

use std::fs;
use studyfrog_core::review::{Rating, Review};
use studyfrog_core::status::Status;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::session::open_vault;
use studyfrog_service::set_status::set_status;
use studyfrog_service::stack_summary::{Happened, stack_summary};
use studyfrog_store::schedule::insert_review_timed;

mod day;
mod the_tree_lists_every_nested_stack_with_its_depth_and_next_due_date;

use day::*;
