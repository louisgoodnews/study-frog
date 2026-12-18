#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The stack browser: pure update logic, and the whole flow against a real vault.

use studyfrog_core::plan::ItemKind;
use studyfrog_core::uid::Uid;
use studyfrog_ui::browse::filter_items;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::effect::EffectBrowse;
use studyfrog_ui::effect::EffectImport;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::{DraftField, Msg};
use studyfrog_ui::state::{ItemRow, NoticeKind, Selection};
use studyfrog_ui::update::update;
#[path = "../common/mod.rs"]
mod common;

mod creating_succeeds_clears_the_forms_and_refreshes_the_open_stack;
mod row;
#[allow(unused_imports)]
use creating_succeeds_clears_the_forms_and_refreshes_the_open_stack::*;

use row::*;
