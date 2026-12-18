#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The navigation history: places are noted as the user moves, Back, Forward and a jump return to them.

use studyfrog_ui::effect::EffectEditor;
use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgEditor;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use common::views::{harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::uid::Uid;
use studyfrog_ui::chrome::ChromeMsg;
use studyfrog_ui::history::{HistoryMsg, MAX, Place, can_back, can_forward, label};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::{Screen, Selection};

mod go;
mod items_are_remembered_with_their_titles_and_reopened_and_unsaved_changes_are_saved_before_leaving;

use go::*;
