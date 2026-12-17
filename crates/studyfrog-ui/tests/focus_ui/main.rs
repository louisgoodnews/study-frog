#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The focus timer in the top bar, across screens, its completion card and its record (STORY-0112).

use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::focus_ui::{FocusMsg, msg};
use studyfrog_ui::library_bulk::LibraryEffect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::recall_types::RecallEffect;
use studyfrog_ui::state::Screen;

mod running;
mod the_menu_pauses_resumes_resets_and_picks_a_preset;
#[allow(unused_imports)]
use the_menu_pauses_resumes_resets_and_picks_a_preset::*;

use running::*;
