//! The settings screen: tabs by domain, with the effective settings (read-only), the reading-speed test and more.

use eframe::egui::{self, Grid, Key};
use studyfrog_core::scheduler::scheduler_name;
use studyfrog_core::settings::AnswerEngine;

use crate::app_settings_ui::{SettingsTab, SettingsTabMsg, current_tab};
use crate::msg::{Msg, MsgVault};
use crate::state::State;
use crate::view::{home_hero, kit, kit_card::spanning_frame, screen_title};

mod scheduling;
mod sections;
mod tab;

use self::scheduling::scheduling;
use self::sections::{answer_comparison, card_section, replay, transfer, view_tracking};
pub use self::tab::{Section, draw, sections_of};
