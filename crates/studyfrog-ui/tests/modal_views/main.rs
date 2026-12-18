#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The create dialog, the vault dialog, the toast and the welcome page, drawn headless.

use studyfrog_ui::effect::EffectImport;
use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::settings::AppSettings;
use studyfrog_service::create_more::NewKind;
use studyfrog_store::overview::VaultOverview;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::modal::{Modal, ModalMsg};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;

mod the_welcome_page_greets_instead_of_asking_for_a_path_and_the_toast_opens_the_vault_dialog;
mod with_dialog;
#[allow(unused_imports)]
use the_welcome_page_greets_instead_of_asking_for_a_path_and_the_toast_opens_the_vault_dialog::*;
#[allow(unused_imports)]
use with_dialog::*;
