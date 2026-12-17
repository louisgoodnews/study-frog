//! Diary settings view: scale visibility, custom scales, and Home hint toggle.

use eframe::egui::{self, Role, TextEdit, WidgetInfo};
use studyfrog_core::diary::STANDARD_SCALES;
use crate::diary_msg::DiaryMsg;
use crate::diary_scales::standard_scale_info;
use crate::diary_types::CustomScaleDef;
use crate::msg::Msg;
use crate::state::State;

mod diary_msg;
mod add_custom_scale_form;

pub use diary_msg::*;
pub(super) use add_custom_scale_form::*;
