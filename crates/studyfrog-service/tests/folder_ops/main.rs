#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Folder and file operations in the service: create, rename, move, delete, rollback, hostile paths (TASK-0203).

use std::fs;
use std::path::{Path, PathBuf};
use studyfrog_core::memory::MemState;
use studyfrog_core::time::UnixMs;
use studyfrog_service::folder_ops::{
    create_folder, delete_path, execute_move_with_fault, move_path, plan_move, rename_path,
    undo_folder_op,
};
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_store::schedule::{StoredMem, load_mem_state_in, save_mem_state_in};

mod dir;
mod test_rollback_on_simulated_failure;

use dir::*;
