#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Empirical stress tests for Milestone 4: Create Menu Due Date/Priority & Note Modal Expansion.

#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use common::views::{harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_calendar::session::EventKind;
use studyfrog_core::civil::Date;
use studyfrog_core::priority::{PRIORITIES, priority_name};
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::create_more::NewKind;
use studyfrog_store::overview::load_indexed_items;
use studyfrog_ui::exec::Worker;
use studyfrog_ui::modal::{Field, Modal, ModalMsg, problem};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::view::modal_size::{NORMAL, reset, set_width, widest, width};

mod dialog_model;
mod test_form_validation_and_adversarial_date_syntax;
#[allow(unused_imports)]
use test_form_validation_and_adversarial_date_syntax::*;

use dialog_model::*;
