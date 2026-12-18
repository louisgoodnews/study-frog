#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Console screen (STORY-0133): the transcript and history, the screen in the egui harness, and
//! its link to a headless instance (answers, served logs and lifecycle events come back as entries).

use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
#[path = "../control_common/mod.rs"]
mod control_common;
use common::views::{harness, open_model};
use control_common::*;
use egui_kittest::kittest::Queryable;
use studyfrog_ui::console_link::{link_new, poll, submit};
use studyfrog_ui::console_ui::lines::entry_of;
use studyfrog_ui::console_ui::{ConsoleMsg, ConsoleState, EntryKind, apply_console};
use studyfrog_ui::control_events::bus_new;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod lines_are_sent_kept_in_the_history_and_walked_with_up_and_down;
mod the_link_brings_back_answers_logs_and_events_from_the_instance;
#[allow(unused_imports)]
use lines_are_sent_kept_in_the_history_and_walked_with_up_and_down::*;
#[allow(unused_imports)]
use the_link_brings_back_answers_logs_and_events_from_the_instance::*;
