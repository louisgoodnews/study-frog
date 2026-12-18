#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Timing the item page: active time counts, idle time does not, and what is recorded.

use studyfrog_ui::effect::EffectRehearsal;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgEditor;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::open_model;
use studyfrog_core::uid::Uid;
use studyfrog_core::views::ViewKind;
use studyfrog_service::document::LoadedDoc;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::{EditAction, Msg};
use studyfrog_ui::state::Screen;

mod card;
mod working_on_the_item_adds_an_edit_event_and_opening_another_item_ends_the_visit;
#[allow(unused_imports)]
use working_on_the_item_adds_an_edit_event_and_opening_another_item_ends_the_visit::*;

use card::*;
