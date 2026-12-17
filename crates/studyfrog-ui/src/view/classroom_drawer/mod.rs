//! The task drawer (TASK-0294): the open task's prompt and rubric, the group thread for group work, the
//! answer editor with Turn in, and the teacher's grade. Every action is a message; nothing is changed here.

use eframe::egui::{self, Button, RichText, TextEdit};
use studyfrog_core::classroom::{Assignment, AssignmentKind, ChatTurn, ClassroomSession, Owner};
use studyfrog_core::classroom_ops::participant_name;
use studyfrog_core::classroom_status::{grade_for, owner_of, submission_for, task_status};
use crate::classroom_types::ClassroomMsg;
use crate::classroom_ui::user_index;
use crate::classroom_work_ui::draft_of;
use crate::msg::Msg;
use crate::state::State;
use crate::view::classroom_grade;
use crate::view::classroom_tasks::status_badge;

mod send;
mod composer;

pub use send::*;
pub(super) use composer::*;
