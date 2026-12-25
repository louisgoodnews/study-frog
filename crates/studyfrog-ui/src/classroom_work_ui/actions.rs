//! Assignment actions of the Classroom reducer: sending group messages, turning in drafts, and asking for grades.

use studyfrog_core::classroom::Owner;
use studyfrog_core::classroom_ops::is_blank;
use studyfrog_core::classroom_status::{owner_of, submission_for};

use super::draft_of;
use crate::classroom_types::ClassroomEffect;
use crate::classroom_ui::{finish_request, turn_effect, user_index};
use crate::effect::Effect;
use crate::model::ui_language::{LangState, label};
use crate::state::State;

/// Looks up a classroom error string in `lang`.
fn msg(lang: &LangState, key: &str) -> String {
    label(lang, key).into_owned()
}

/// Writes the group composer text as the user to the open group task's thread.
pub(super) fn send_group(state: &mut State) -> Vec<Effect> {
    if state.classroom.busy {
        return Vec::new();
    }
    let text = state.classroom.group_input.trim().to_owned();
    if is_blank(&text) {
        state.classroom.error = Some(msg(&state.lang, "ui-agent-classroom-need-group-msg"));
        return Vec::new();
    }
    let open = state.classroom.open_task;
    let outcome = turn_effect(state, |s, provider| {
        let assignment =
            open.ok_or_else(|| msg(&state.lang, "ui-agent-classroom-need-group-task"))?;
        let user =
            user_index(s).ok_or_else(|| msg(&state.lang, "ui-agent-classroom-no-user-speak"))?;
        let Some(Owner::Group(group)) = owner_of(s, assignment, user) else {
            return Err(msg(&state.lang, "ui-agent-classroom-group-member-only"));
        };
        Ok(ClassroomEffect::GroupMessage {
            id: s.id,
            provider,
            assignment,
            group,
            text,
        })
    });
    if outcome.is_ok() {
        state.classroom.group_input.clear();
    }
    finish_request(state, outcome)
}

/// Turns in the drafted answer for the open task as the user. The draft must not be blank.
pub(super) fn turn_in(state: &mut State) -> Vec<Effect> {
    if state.classroom.busy {
        return Vec::new();
    }
    let open = state.classroom.open_task;
    let draft = open
        .map(|id| draft_of(&state.classroom.drafts, id).to_owned())
        .unwrap_or_default();
    let outcome = turn_effect(state, |s, provider| {
        let assignment = open.ok_or_else(|| msg(&state.lang, "ui-agent-classroom-need-task"))?;
        let user =
            user_index(s).ok_or_else(|| msg(&state.lang, "ui-agent-classroom-no-user-turn-in"))?;
        let owner = owner_of(s, assignment, user)
            .ok_or_else(|| msg(&state.lang, "ui-agent-classroom-not-yours-turn-in"))?;
        if submission_for(s, assignment, owner).is_some() {
            return Err(msg(&state.lang, "ui-agent-classroom-already-turned-in"));
        }
        if is_blank(&draft) {
            return Err(msg(&state.lang, "ui-agent-classroom-need-draft"));
        }
        Ok(ClassroomEffect::TurnIn {
            id: s.id,
            provider,
            assignment,
            submitter: user,
            text: draft.trim().to_owned(),
        })
    });
    finish_request(state, outcome)
}

/// Asks the teacher to grade the user's turned-in answer to the open task.
pub(super) fn ask_grade(state: &mut State) -> Vec<Effect> {
    if state.classroom.busy {
        return Vec::new();
    }
    let open = state.classroom.open_task;
    let outcome = turn_effect(state, |s, provider| {
        let assignment = open.ok_or_else(|| msg(&state.lang, "ui-agent-classroom-need-task"))?;
        let user =
            user_index(s).ok_or_else(|| msg(&state.lang, "ui-agent-classroom-no-user-grade"))?;
        let owner = owner_of(s, assignment, user)
            .ok_or_else(|| msg(&state.lang, "ui-agent-classroom-not-yours-grade"))?;
        match submission_for(s, assignment, owner) {
            None => Err(msg(&state.lang, "ui-agent-classroom-turn-in-first")),
            Some(sub) if sub.grade.is_some() => {
                Err(msg(&state.lang, "ui-agent-classroom-already-graded"))
            }
            Some(_) => Ok(ClassroomEffect::Grade {
                id: s.id,
                provider,
                assignment,
                owner,
            }),
        }
    });
    finish_request(state, outcome)
}
