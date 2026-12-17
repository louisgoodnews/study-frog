//! The Classroom screen's reducer (TASK-0293): pure updates to the state and the effects they ask for.
//! Every turn is one effect; while one runs, the controls are held back (`busy`).
mod rest;
pub use rest::*;

use studyfrog_agent::lecture_student::PRESET_PERSONAS;
use studyfrog_agent::provider::Provider;
use studyfrog_core::classroom::{ClassroomSession, Participant, SourceRef};
use studyfrog_core::classroom_ops::is_blank;
use studyfrog_service::classroom_task::Assignees;

pub mod saved;
mod selection;
use crate::classroom_types::{ClassroomEffect, ClassroomMsg};
use crate::effect::Effect;
use crate::state::State;
use selection::check_student;
pub(crate) use selection::{chosen_provider, is_chosen, user_index};

/// The most simulated students a session takes: the built-in presets.
pub const MAX_STUDENTS: usize = PRESET_PERSONAS.len();

/// Advance the Classroom screen by one message and return the effects to run.
pub fn update(state: &mut State, msg: ClassroomMsg) -> Vec<Effect> {
    apply(state, msg)
}

/// Applies one classroom message to the state and returns the effects it needs.
fn apply(state: &mut State, msg: ClassroomMsg) -> Vec<Effect> {
    match msg {
        ClassroomMsg::Section(section) => {
            state.classroom.section = section;
            Vec::new()
        }
        ClassroomMsg::Title(title) => {
            state.classroom.title = title;
            Vec::new()
        }
        ClassroomMsg::ToggleSource(source) => {
            toggle_source(&mut state.classroom.sources, source);
            Vec::new()
        }
        ClassroomMsg::Students(n) => {
            state.classroom.students = n.min(MAX_STUDENTS);
            Vec::new()
        }
        ClassroomMsg::ChooseProvider(name) => {
            state.classroom.provider = Some(name);
            Vec::new()
        }
        ClassroomMsg::Input(text) => {
            state.classroom.input = text;
            Vec::new()
        }
        ClassroomMsg::Start => start(state),
        ClassroomMsg::Advance => turn(state, |s, provider| {
            Ok(ClassroomEffect::Advance { id: s.id, provider })
        }),
        ClassroomMsg::AskStudent(student) => turn(state, |s, provider| {
            check_student(s, student)?;
            Ok(ClassroomEffect::AskStudent {
                id: s.id,
                provider,
                student,
            })
        }),
        ClassroomMsg::Say => say(state),
        ClassroomMsg::AssignTask => turn(state, |s, provider| {
            let user = user_index(s).ok_or("This session has no user to set a task for.")?;
            Ok(ClassroomEffect::AssignTask {
                id: s.id,
                provider,
                assignees: Assignees::Solo(user),
            })
        }),
        ClassroomMsg::OpenTask(_)
        | ClassroomMsg::DraftEdit(_)
        | ClassroomMsg::GroupInput(_)
        | ClassroomMsg::SendGroup
        | ClassroomMsg::TurnIn
        | ClassroomMsg::AskGrade
        | ClassroomMsg::AssignGroups => crate::classroom_work_ui::apply(state, msg),
        ClassroomMsg::Saved(msg) => saved::apply(state, msg),
        ClassroomMsg::Leave => {
            if !state.classroom.busy {
                state.classroom.session = None;
                state.classroom.error = None;
            }
            saved::refresh()
        }
        ClassroomMsg::Done { session, error } => {
            state.classroom.busy = false;
            state.classroom.session = session.or_else(|| state.classroom.session.take());
            state.classroom.error = error;
            saved::refresh()
        }
    }
}

/// Adds the source when it is not chosen, removes it when it is.
fn toggle_source(sources: &mut Vec<SourceRef>, source: SourceRef) {
    match sources.iter().position(|s| *s == source) {
        Some(at) => {
            sources.remove(at);
        }
        None => sources.push(source),
    }
}
