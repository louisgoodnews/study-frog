use super::*;
use crate::model::ui_language::label;
use crate::view::help::tr;

/// The most simulated students a session takes: the built-in presets.
pub const MAX_STUDENTS: usize = PRESET_PERSONAS.len();

/// Advance the Classroom screen by one message and return the effects to run.
pub fn update(state: &mut State, msg: ClassroomMsg) -> Vec<Effect> {
    apply(state, msg)
}

/// Applies one classroom message to the state and returns the effects it needs.
pub(in super::super) fn apply(state: &mut State, msg: ClassroomMsg) -> Vec<Effect> {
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
            let user = user_index(s).ok_or_else(|| tr("ui-agent-classroom-no-user-task"))?;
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
pub(in super::super) fn toggle_source(sources: &mut Vec<SourceRef>, source: SourceRef) {
    match sources.iter().position(|s| *s == source) {
        Some(at) => {
            sources.remove(at);
        }
        None => sources.push(source),
    }
}

/// Creates a session from the form. Refused with a message when no source or no model is chosen.
pub(in super::super) fn start(state: &mut State) -> Vec<Effect> {
    if state.classroom.busy {
        return Vec::new();
    }
    let outcome = start_effect(state);
    finish_request(state, outcome)
}

/// Builds the effect that starts a classroom session from the chosen sources, participants and model, titled Classroom when no title was given; it fails when no source is chosen.
pub(in super::super) fn start_effect(state: &State) -> Result<ClassroomEffect, String> {
    if state.classroom.sources.is_empty() {
        return Err(label(&state.lang, "ui-agent-classroom-need-source").into_owned());
    }
    let provider = chosen_provider(state)?;
    let title = state.classroom.title.trim();
    let title = if title.is_empty() {
        label(&state.lang, "ui-agent-classroom-headline").into_owned()
    } else {
        title.to_owned()
    };
    Ok(ClassroomEffect::Start {
        title,
        sources: state.classroom.sources.clone(),
        participants: participants(state.classroom.students),
        provider,
    })
}

/// The teacher, the user and `students` simulated students, in that order.
pub fn participants(students: usize) -> Vec<Participant> {
    let mut out = vec![
        Participant::Teacher {
            name: tr("ui-agent-classroom-role-teacher"),
        },
        Participant::User {
            name: tr("ui-agent-chat-you"),
        },
    ];
    out.extend(
        PRESET_PERSONAS
            .iter()
            .take(students.min(MAX_STUDENTS))
            .map(|p| Participant::SimulatedStudent {
                name: p.name.to_owned(),
            }),
    );
    out
}
