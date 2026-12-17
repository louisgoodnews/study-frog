#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0206: the Prompts tab lists the prompts, saves one or all of them, and the import dialog points to it.

use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use common::{run_to_idle, temp_dir};
use egui_kittest::kittest::Queryable;
use std::path::PathBuf;
use std::sync::Mutex;
use studyfrog_service::prompts_meta::PromptCategory;
use studyfrog_ui::agent_types::{AgentMsg, AgentTab};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::worker_new;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::prompts_ui::{PromptsEffect, PromptsMsg, visible_prompts};
use studyfrog_ui::state::Screen;

mod a_picked_option_replaces_the_one_before_and_goes_with_save;
mod folder;

use folder::*;
