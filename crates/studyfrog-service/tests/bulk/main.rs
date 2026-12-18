#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Bulk edits from the library: every kind of edit, the reasons for skipping, undo, and saved filters.

use std::fs;
use std::path::PathBuf;
use studyfrog_config::filters::SavedFilter;
use studyfrog_core::priority::Priority;
use studyfrog_core::status::Status;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::bulk::{BulkEdit, bulk_apply, bulk_undo};
use studyfrog_service::filters::{delete_filter, load_filters, save_filter};
use studyfrog_service::session::{ServiceError, open_vault};

mod adding_to_a_stack_records_a_reference_and_undo_reverses_it;
mod dir;

use dir::*;
