#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The notification center's lists: filters, days, what a click opens and what is stored.

use studyfrog_ui::effect::EffectEditor;
use studyfrog_ui::effect::EffectPlanner;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::open_model;
use studyfrog_core::uid::Uid;
use studyfrog_ui::chrome::{ChromeMsg, Menu};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::notify::{
    Notification, NotifyEffect, NotifyFilter, NotifyMsg, NotifyTarget, by_day, visible,
};
use studyfrog_ui::notify_types::{from_stored, to_stored};
use studyfrog_ui::state::{NoticeKind, Screen};

mod a_notification_list_belongs_to_its_vault;
mod now;
#[allow(unused_imports)]
use a_notification_list_belongs_to_its_vault::*;

use now::*;
