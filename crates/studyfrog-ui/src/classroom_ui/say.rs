use super::*;

/// Sends the composer text as the user. Blank text is refused before anything is queued.
pub(in super::super) fn say(state: &mut State) -> Vec<Effect> {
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
