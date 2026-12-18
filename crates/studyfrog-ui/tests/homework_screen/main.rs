#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The homework planner screen (STORY-0167): the dialog's rules and the screen's transitions.
//! Pure update, no I/O.

use studyfrog_calendar::homework::{ChecklistItem, HomeworkItem, HomeworkPriority, HomeworkStatus};
use studyfrog_calendar::homework_query::HomeworkTab;
use studyfrog_core::civil::{Date, LocalTime};
use studyfrog_core::uid::Uid;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::homework_form::{HomeworkEdit, form_of, new_form, to_item};
use studyfrog_ui::homework_msg::HomeworkEffect;
use studyfrog_ui::homework_msg::HomeworkMsg;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::State;
use studyfrog_ui::update::update;

mod day;
mod editing_keeps_the_start_status_and_ticked_steps;

use day::*;
