#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The saved classroom sessions (TASK-0295): the browser under the form, resume where it left off,
//! Markdown export and confirmed delete. The worker runs against the sample vault; no model is called
//! beyond the fake local one.

use classroom_common::{asked, classroom, online, sized, started};
use common::flow::send;
use egui_kittest::kittest::Queryable;
use studyfrog_core::uid::Uid;
use studyfrog_ui::classroom_types::{ClassroomEffect, ClassroomMsg, SavedEffect, SavedMsg};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::Model;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;
#[path = "../classroom_common/mod.rs"]
mod classroom_common;
#[path = "../common/mod.rs"]
mod common;

mod saved_msg;
mod the_browser_buttons_ask_the_right_effects_and_delete_waits_for_the_confirm_button;

use saved_msg::*;
