#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Create dialog laid out like Jira's: stack and type at the top, resizable editors, priority and difficulty.

use studyfrog_ui::effect::EffectImport;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::event::Difficulty;
use studyfrog_core::priority::Priority;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::modal::{Modal, ModalMsg};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;

mod closing_a_filled_dialog_asks_first_and_an_untouched_one_closes_at_once;
mod with_dialog;

use with_dialog::*;
