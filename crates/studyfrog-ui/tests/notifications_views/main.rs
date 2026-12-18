#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The notification panel under the bell, headless.

#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_ui::chrome::{ChromeMsg, Menu, unread};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::notify::{Notification, NotifyFilter, NotifyTarget};
use studyfrog_ui::state::{NoticeKind, Screen};

mod a_notification_with_a_target_is_a_link_that_opens_it;
mod now_ms;

use now_ms::*;
