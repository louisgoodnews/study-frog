//! The Classroom assignment reducer (TASK-0294): the open task, the drafted answer, the group thread,
//! and the requests to turn in, grade and assign group work. Each request is one effect; the rules
//! (who may write, what locks) are the service's, and the reducer only refuses what is obviously wrong.

use studyfrog_core::uid::Uid;
use studyfrog_service::classroom_task::Assignees;

mod actions;

use self::actions::{ask_grade, send_group, turn_in};
use crate::classroom_types::{ClassroomEffect, ClassroomMsg};
use crate::classroom_ui::turn;
use crate::effect::Effect;
use crate::state::State;

/// The students of a group task are split into groups of this many.
const GROUP_SIZE: usize = 2;

/// Advances the assignment screen by one message. Messages of other areas are not expected here.
pub fn apply(state: &mut State, msg: ClassroomMsg) -> Vec<Effect> {
    match msg {
        ClassroomMsg::OpenTask(task) => {
            state.classroom.open_task = task;
            state.classroom.error = None;
            Vec::new()
        }
        ClassroomMsg::DraftEdit(text) => {
            if let Some(id) = state.classroom.open_task {
                set_draft(&mut state.classroom.drafts, id, text);
            }
            Vec::new()
        }
        ClassroomMsg::GroupInput(text) => {
            state.classroom.group_input = text;
            Vec::new()
        }
        ClassroomMsg::SendGroup => send_group(state),
        ClassroomMsg::TurnIn => turn_in(state),
        ClassroomMsg::AskGrade => ask_grade(state),
        ClassroomMsg::AssignGroups => turn(state, |s, provider| {
            Ok(ClassroomEffect::AssignTask {
                id: s.id,
                provider,
                assignees: Assignees::Groups { size: GROUP_SIZE },
            })
        }),
        _ => Vec::new(),
    }
}

/// Sets the drafted answer for one assignment, adding its slot the first time.
fn set_draft(drafts: &mut Vec<(Uid, String)>, id: Uid, text: String) {
    match drafts.iter_mut().find(|(d, _)| *d == id) {
        Some(slot) => slot.1 = text,
        None => drafts.push((id, text)),
    }
}

/// The drafted answer for an assignment; empty when nothing was drafted.
pub fn draft_of(drafts: &[(Uid, String)], id: Uid) -> &str {
    drafts
        .iter()
        .find(|(d, _)| *d == id)
        .map_or("", |(_, text)| text.as_str())
}
