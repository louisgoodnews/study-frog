//! Exam Scheduler form and workload preview view (EPIC-076, TASK-0309).
//!
//! Complies with Invariant P1: zero inherent impl blocks; all logic in free functions.

use eframe::egui::{self, RichText};
use studyfrog_calendar::exam_plan::ExamTarget;
use studyfrog_core::civil::format_date;
use crate::msg::Msg;
use crate::planner::PlanMsg;
use crate::planner::exam_sched::{ExamSchedForm, ExamSchedMsg};
use crate::state::State;
use crate::theme::palette_of;
use crate::view::date_picker::{date_field, today_of};
use crate::view::widgets::text_field;
use crate::view::{home_hero, kit};

mod send;
mod draw_form;
mod side_section;

pub(super) use send::*;
pub(super) use draw_form::*;
pub(super) use side_section::*;
