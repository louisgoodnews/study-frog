#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Reminders arriving, the due date in the create dialog, and the calendar entry form.

use studyfrog_ui::effect::EffectImport;
use studyfrog_ui::effect::EffectPlanner;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_calendar::reminders::{DueAll, DueReminder};
use studyfrog_calendar::session::EventKind;
use studyfrog_core::civil::date_new;
use studyfrog_core::uid::Uid;
use studyfrog_service::create_more::NewKind;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::modal::{Field, Modal, ModalMsg};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::planner::PlanMsg;
use studyfrog_ui::reminder_ui::{CHECK_EVERY, reminder_text};
use studyfrog_ui::state::Screen;

mod due;
mod the_create_dialog_offers_a_due_date_and_reminders_for_a_stack_only;
#[allow(unused_imports)]
use due::*;
#[allow(unused_imports)]
use the_create_dialog_offers_a_due_date_and_reminders_for_a_stack_only::*;
