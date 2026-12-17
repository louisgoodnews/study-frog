#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The header, the rehearsal top strip, the Reports tab row, the week view and the toasts stay inside the
//! window and off each other at the sizes the app is used at (BUG-0021, BUG-0032, BUG-0035, BUG-0036).

#[path = "../common/mod.rs"]
mod common;
use common::views::{App, open_model, running_model};
use eframe::egui::{self, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use studyfrog_core::civil::date_new;
use studyfrog_core::run::RunMode;
use studyfrog_ui::calendar_mode::CalendarViewMode;
use studyfrog_ui::modal_types::{Toast, ToastAction};
use studyfrog_ui::model::{Model, frame};
use studyfrog_ui::state::Screen;

mod build;
mod reminder_toasts_do_not_cover_the_day_views_add_session_button;
#[allow(unused_imports)]
use reminder_toasts_do_not_cover_the_day_views_add_session_button::*;

use build::*;
