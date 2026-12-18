#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0200: the editor saves by itself, token by token, and before anything that leaves it.

use studyfrog_ui::effect::EffectEditor;
use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgEditor;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::{run_to_idle, temp_dir};
use std::fs;
use studyfrog_core::uid::Uid;
use studyfrog_ui::editor::is_dirty;
use studyfrog_ui::editor_save::{SAVE_AFTER_MS, token::token_done};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::{EditAction, Msg};
use studyfrog_ui::state::Screen;

mod a_file_changed_elsewhere_is_never_overwritten_until_the_user_chooses;
mod alpha;
#[allow(unused_imports)]
use a_file_changed_elsewhere_is_never_overwritten_until_the_user_chooses::*;

use alpha::*;
