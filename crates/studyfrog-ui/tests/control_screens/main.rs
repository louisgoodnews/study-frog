#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The screens that had only `nav` (achievements, graph, assistant, settings, match, folders, PDF open)
//! and `stack delete`: words, class, and headless answers on a sample vault (STORY-0124, EPIC-064).

#[path = "../common/mod.rs"]
mod common;
#[path = "../control_common/mod.rs"]
mod control_common;
use control_common::*;
use studyfrog_ui::control_cmd::screens::{
    AchFilter, AchievementsCmd, AssistantCmd, FoldersCmd, MatchCmd, ScreenCmd, SettingsCmd,
};
use studyfrog_ui::control_cmd::{Class, Command, StackCmd, class_of};

mod achievements_list_the_entries_with_their_progress;
mod cmd;
#[allow(unused_imports)]
use achievements_list_the_entries_with_their_progress::*;
#[allow(unused_imports)]
use cmd::*;
