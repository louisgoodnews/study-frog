#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The homework commands of the control protocol (STORY-0190): words, policy, plan and answer.

use serde_json::json;
use studyfrog_calendar::homework::HomeworkPriority;
use studyfrog_calendar::homework_query::HomeworkTab;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_ui::control_cmd::{Class, Command, HomeworkCmd, HomeworkNew, class_of};
use studyfrog_ui::control_parse::parse_words;
use studyfrog_ui::control_plan::plan_for;
use studyfrog_ui::control_reply::reply_line;
use studyfrog_ui::homework_msg::HomeworkMsg;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::State;

mod a_subject_is_a_stack_folder_or_all_and_reading_it_is_allowed;
mod id;
#[allow(unused_imports)]
use a_subject_is_a_stack_folder_or_all_and_reading_it_is_allowed::*;
#[allow(unused_imports)]
use id::*;
