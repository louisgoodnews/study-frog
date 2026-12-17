#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The calendar and board screens, headless, including the accessibility audit.

use studyfrog_ui::effect::EffectPlanner;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_board::edit::add_card;
use studyfrog_board::model::{MoveMode, board_default, card_new};
use studyfrog_calendar::session::{Ends, Repeat, Session};
use studyfrog_core::civil::{LocalTime, date_new};
use studyfrog_core::uid::Uid;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::kanban::BoardMsg;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::planner::PlanMsg;
use studyfrog_ui::state::Screen;

mod session;
mod the_board_shows_wip_counts_and_flags_a_column_over_its_limit;
#[allow(unused_imports)]
use the_board_shows_wip_counts_and_flags_a_column_over_its_limit::*;

use session::*;
