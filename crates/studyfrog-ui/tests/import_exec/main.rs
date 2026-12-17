#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Importing and making cards through the executor and the library screen.

use studyfrog_ui::effect::EffectImport;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgImport;
#[path = "../common/mod.rs"]
mod common;
use common::ext::{model_in_stack, registry};
use common::views::{assert_all_named, harness, open_model};
use common::{NOW_NS, TempDir, sample_vault, temp_dir};
use egui_kittest::kittest::Queryable;
use std::fs;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, execute, worker_with_host};
use studyfrog_ui::host::Host;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Selection;

mod the_import_dialog_offers_card_types_and_files_only_when_extensions_exist;
mod worker_with_registry;
#[allow(unused_imports)]
use the_import_dialog_offers_card_types_and_files_only_when_extensions_exist::*;
#[allow(unused_imports)]
use worker_with_registry::*;
