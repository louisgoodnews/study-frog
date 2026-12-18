#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The help screen's logic: the page for each screen, links, back, search and the user's pages.

use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use studyfrog_service::help::PageRef;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::help_types::{HelpEffect, HelpMsg};
use studyfrog_ui::help_ui::page_for;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::{Screen, Selection, State};

mod a_bad_name_is_refused_before_saving_and_the_text_is_kept;
mod help;
#[allow(unused_imports)]
use a_bad_name_is_refused_before_saving_and_the_text_is_kept::*;

use help::*;
