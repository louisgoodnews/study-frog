#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The notification center's logic: records, read state, filters, days, targets and what is stored.

#[path = "../common/mod.rs"]
mod common;
use common::views::open_model;
use studyfrog_ui::chrome::{ChromeMsg, unread};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::notify::{MAX_AGE_MS, MAX_NOTIFICATIONS, Notification, NotifyEffect, NotifyMsg};
use studyfrog_ui::state::NoticeKind;

mod now;
mod reading_and_unreading_one_or_all_are_stored;
#[allow(unused_imports)]
use reading_and_unreading_one_or_all_are_stored::*;

use now::*;
