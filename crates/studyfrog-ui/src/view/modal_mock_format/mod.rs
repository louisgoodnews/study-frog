//! Interactive modal for configuring mock exam item formats and mix (STORY-0207).

use eframe::egui::{self, Align, Layout, RichText, Role, WidgetInfo};
use studyfrog_rehearsal::exam_format::{
    ALL_EXAM_FORMATS, ExamItemFormat, FormatPlan, MAX_EXAM_QUESTIONS, MixMode, format_index,
    format_label, plan_count, resolve_format_plan, resolved_mix_total,
};
use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::setup::mock_exam::MockExamMsg;
use crate::setup::mock_exam::format_modal::{FormatModalMsg, MockExamFormatModal};
use crate::theme::palette_of;
use crate::view::icons::{Glyph, icon_button};
use crate::view::kit;

mod send;
mod format_row;

pub use send::*;
pub(super) use format_row::*;
