#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The control protocol's pure state serializer, command plans and answers.

use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgEditor;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use serde_json::{Value, json};
use studyfrog_ui::control_cmd::{Command, ItemCmd};
use studyfrog_ui::control_parse::parse_request;
use studyfrog_ui::control_plan::{plan_for, resolve_item, resolve_stack};
use studyfrog_ui::control_reply::{err_line, event_line, ok_line, result_for};
use studyfrog_ui::control_state::{screen_name, state_json};
use studyfrog_ui::control_words::screen_by_name;
use studyfrog_ui::msg::{EditAction, Msg};
use studyfrog_ui::state::{Notice, NoticeKind, Screen, State};

mod a_new_error_notice_turns_the_answer_into_an_error;
mod cmd;
#[allow(unused_imports)]
use a_new_error_notice_turns_the_answer_into_an_error::*;
#[allow(unused_imports)]
use cmd::*;
