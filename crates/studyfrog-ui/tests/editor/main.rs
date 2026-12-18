#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The editor: form model, and the open - edit - save flow against a real vault.

use common::{run_to_idle, temp_dir};
use std::fs;
use studyfrog_core::uid::Uid;
use studyfrog_md::doc::Doc;
use studyfrog_md::parse::parse_doc;
use studyfrog_ui::edit_form::{apply_form, form_from_doc};
use studyfrog_ui::editor::is_dirty;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgEditor;
use studyfrog_ui::msg::MsgVault;
use studyfrog_ui::msg::{EditAction, Msg};
use studyfrog_ui::state::{NoticeKind, Screen};
#[path = "../common/mod.rs"]
mod common;

mod a_file_changed_elsewhere_blocks_the_save_until_reloaded;
mod alpha;
#[allow(unused_imports)]
use a_file_changed_elsewhere_blocks_the_save_until_reloaded::*;

use alpha::*;
