#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The contrastive drill (STORY-0111): opened from a confused pair or 2-4 selected items, matched, compared
//! side by side and kept as hints or a comparison note.

use studyfrog_ui::effect::EffectVault;
#[path = "../common/mod.rs"]
mod common;
use common::analytics::analytics;
use common::flow::send;
use common::reports::bundle;
use common::views::{assert_all_named, harness, lib_item, open_model};
use common::{run_to_idle, temp_dir};
use egui_kittest::kittest::Queryable;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::contrast::{ContrastItem, ContrastTarget};
use studyfrog_ui::contrast::{ContrastMsg, msg, right, shuffled};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::worker_new;
use studyfrog_ui::explorer_ui::ReportTab;
use studyfrog_ui::library_bulk::{BulkMsg, LibraryEffect};
use studyfrog_ui::library_ui::LibraryMsg;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::recall_types::RecallEffect;
use studyfrog_ui::state::Screen;

mod item;
mod matching_checking_comparing_and_keeping_the_distinction;
#[allow(unused_imports)]
use matching_checking_comparing_and_keeping_the_distinction::*;

use item::*;
