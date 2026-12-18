#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! UI tests for the Diary screen.

use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use std::collections::BTreeMap;
use studyfrog_core::civil::Date;
use studyfrog_core::diary::RatingValue;
use studyfrog_core::uid::Uid;
use studyfrog_store::diary::StoredDiaryEntry;
use studyfrog_ui::diary_filter::filter_entries;
use studyfrog_ui::diary_msg::DiaryMsg;
use studyfrog_ui::diary_types::{DiaryEffect, DiaryViewMode};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod editing_an_entry;
mod sample_entry;

use sample_entry::*;
