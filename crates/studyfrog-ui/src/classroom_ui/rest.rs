use super::*;

/// Creates a session from the form. Refused with a message when no source or no model is chosen.
pub(in crate::classroom_ui) fn start(state: &mut State) -> Vec<Effect> {
    if state.classroom.busy {
        return Vec::new();
    }
    let outcome = start_effect(state);
    finish_request(state, outcome)
}

/// Builds the effect that starts a classroom session from the chosen sources, participants and model, titled Classroom when no title was given; it fails when no source is chosen.
pub(in crate::classroom_ui) fn start_effect(state: &State) -> Result<ClassroomEffect, String> {
    if state.classroom.sources.is_empty() {
        return Err("Choose at least one stack or PDF to teach from.".to_owned());
    }
    let provider = chosen_provider(state)?;
    let title = state.classroom.title.trim();
    let title = if title.is_empty() { "Classroom" } else { title };
    Ok(ClassroomEffect::Start {
        title: title.to_owned(),
        sources: state.classroom.sources.clone(),
        participants: participants(state.classroom.students),
        provider,
    })
}

/// The teacher, the user and `students` simulated students, in that order.
pub fn participants(students: usize) -> Vec<Participant> {
    let mut out = vec![
        Participant::Teacher {
            name: "Teacher".to_owned(),
        },
        Participant::User {
            name: "You".to_owned(),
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

/// Sends the composer text as the user. Blank text is refused before anything is queued.
pub(in crate::classroom_ui) fn say(state: &mut State) -> Vec<Effect> {
    if state.classroom.busy {
        return Vec::new();
    }
    let text = state.classroom.input.trim().to_owned();
    if is_blank(&text) {
        state.classroom.error = Some("Type a question or comment first.".to_owned());
        return Vec::new();
    }
    let outcome = turn_effect(state, |s, provider| {
        let user = user_index(s).ok_or("This session has no user to speak for.")?;
        Ok(ClassroomEffect::Say {
            id: s.id,
            provider,
            user,
            text,
        })
    });
    if outcome.is_ok() {
        state.classroom.input.clear();
    }
    finish_request(state, outcome)
}

/// Runs a turn on the session on screen, unless one is already running.
pub(crate) fn turn(
    state: &mut State,
    build: impl FnOnce(&ClassroomSession, Provider) -> Result<ClassroomEffect, String>,
) -> Vec<Effect> {
    if state.classroom.busy {
        return Vec::new();
    }
    let outcome = turn_effect(state, build);
    finish_request(state, outcome)
}

/// Builds the effect for a turn of the running classroom session with the chosen model, or fails when no session has started.
pub(crate) fn turn_effect(
    state: &State,
    build: impl FnOnce(&ClassroomSession, Provider) -> Result<ClassroomEffect, String>,
) -> Result<ClassroomEffect, String> {
    let session = state
        .classroom
        .session
        .as_ref()
        .ok_or("Start a session first.")?;
    build(session, chosen_provider(state)?)
}

/// Sets the busy flag and asks for the effect when it was built, or records why it was not.
pub(crate) fn finish_request(
    state: &mut State,
    outcome: Result<ClassroomEffect, String>,
) -> Vec<Effect> {
    match outcome {
        Ok(effect) => {
            state.classroom.busy = true;
            state.classroom.error = None;
            vec![Effect::Classroom(effect)]
        }
        Err(reason) => {
            state.classroom.error = Some(reason);
            Vec::new()
        }
    }
}
