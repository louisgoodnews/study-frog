#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The widget commands of the control protocol (`ui tree`, `ui find`, `ui click`): words, class, the
//! answers from a frame's tree, and the headless refusal (the tree is in the window). EPIC-038, EPIC-064.

#[path = "../common/mod.rs"]
mod common;
#[path = "../control_common/mod.rs"]
mod control_common;
use control_common::*;
use eframe::egui::accesskit::{Action, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use studyfrog_ui::control_cmd::ui::UiCmd;
use studyfrog_ui::control_cmd::{Class, Command, class_of};
use studyfrog_ui::control_reply::ui::{click_request, find, find_json, pick, tree_json, widgets};
use studyfrog_ui::control_window::ui::destructive;

mod a_click_is_refused_when_writing_is_switched_off;
mod cmd;
mod scroll_resize;
#[allow(unused_imports)]
use a_click_is_refused_when_writing_is_switched_off::*;
#[allow(unused_imports)]
use cmd::*;
#[allow(unused_imports)]
use scroll_resize::*;
