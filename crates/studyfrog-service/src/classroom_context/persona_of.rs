use super::*;

/// The persona of the simulated student at `index`: their name from the session, and a stance from
/// the presets by their order among the students, so the first is the curious beginner. Refused when that participant is not a student.
pub fn persona_of(session: &ClassroomSession, index: usize) -> Result<Persona<'_>, ServiceError> {
    match session.participants.get(index) {
        Some(Participant::SimulatedStudent { name }) => Ok(Persona {
            name,
            stance: PRESET_PERSONAS[student_ordinal(session, index) % PRESET_PERSONAS.len()].stance,
        }),
        Some(_) => Err(ServiceError::Invalid(
            "only a simulated student can ask a question".to_owned(),
        )),
        None => Err(classroom_error(ClassroomError::UnknownParticipant(index))),
    }
}

/// How many simulated students come before the participant at `index`: 0 for the first student.
pub(super) fn student_ordinal(session: &ClassroomSession, index: usize) -> usize {
    session.participants[..index]
        .iter()
        .filter(|p| matches!(p, Participant::SimulatedStudent { .. }))
        .count()
}

/// The budget for one turn, in characters.
pub fn budget_chars() -> usize {
    chars_for_tokens(LECTURE_BUDGET_TOKENS)
}

/// The packed context of one turn: the excerpts and recent lines that fit the budget. `pack` is given
/// the summary as empty because the session does not keep a rolling summary yet.
pub fn fit<'a>(
    excerpts: &[&'a str],
    lines: &[Line<'a>],
) -> studyfrog_agent::lecture_budget::Packed<'a> {
    pack(budget_chars(), "", excerpts, lines)
}
