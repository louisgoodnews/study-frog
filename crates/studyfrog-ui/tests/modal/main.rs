#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The create dialog, the vault dialog and the first-launch toast (update logic).

use studyfrog_ui::effect::EffectBrowse;
use studyfrog_ui::effect::EffectImport;
use studyfrog_ui::effect::EffectPlanner;
use studyfrog_ui::effect::EffectReports;
use studyfrog_ui::msg::MsgBrowse;
#[path = "../common/mod.rs"]
mod common;
use common::views::open_model;
use studyfrog_core::event::Difficulty;
use studyfrog_core::priority::Priority;
use studyfrog_service::create_more::{Created, NewKind};
use studyfrog_store::overview::VaultOverview;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::modal::{CreateOutcome, Field, Modal, ModalMsg, problem};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::{Screen, Selection};

mod a_finished_creation_closes_the_dialog_or_keeps_it_for_the_next_one;
mod modal;
#[allow(unused_imports)]
use a_finished_creation_closes_the_dialog_or_keeps_it_for_the_next_one::*;

use modal::*;
