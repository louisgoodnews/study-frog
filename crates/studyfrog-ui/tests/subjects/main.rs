#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Teachers and subjects on the settings screen.

use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_config::subjects::{Subject, SubjectBook};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::msg::MsgEditor;
use studyfrog_ui::state::Screen;
use studyfrog_ui::subjects_ui::SubjectsMsg;
#[path = "../common/mod.rs"]
mod common;

mod a_stack_page_picks_subjects_and_saves_them_in_its_front_matter;
mod model;

use model::*;
