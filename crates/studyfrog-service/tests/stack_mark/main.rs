#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Marking a normal folder as a stack, and unmarking a stack into a normal folder (TASK-0217).

use std::fs;
use std::path::PathBuf;
use studyfrog_core::status::Status;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::create::IdSource;
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_service::stack_mark::{
    list_normal_folders, mark_as_stack, plan_unmark, undo_mark_change, unmark_stack,
};

mod dir;
mod unmarking_a_stack_removes_mark_drops_references_and_can_be_undone;

use dir::*;
