//! A simulated student's question in a classroom session: the student's prompt, with the questions
//! already asked, then the question stored as a turn of that student.

use studyfrog_agent::lecture_student::student_messages;
use studyfrog_core::classroom::ClassroomSession;
use studyfrog_core::time::UnixMs;

use super::store_turn;
use crate::classroom_context::{
    Lecture, excerpts_from, fit, lines_of, load, model_error, persona_of, segment_of,
};
use crate::classroom_material::lecture_material;
use crate::classroom_model::{Model, check_consent};
use crate::session::ServiceError;

/// A simulated student asks one question. The question is stored as a turn of that student and returned.
pub(super) fn student_question(
    lecture: &Lecture<'_>,
    model: &mut Model<'_>,
    at: UnixMs,
    student: usize,
) -> Result<String, ServiceError> {
    check_consent(lecture.provider)?;
    let mut session = load(lecture)?;
    let question = ask_student(lecture, &session, model, student)?;
    store_turn(lecture, &mut session, student, at, &question)?;
    Ok(question)
}

/// Builds the student's prompt, with the questions they already asked, and returns the question.
fn ask_student(
    lecture: &Lecture<'_>,
    session: &ClassroomSession,
    model: &mut Model<'_>,
    student: usize,
) -> Result<String, ServiceError> {
    let persona = persona_of(session, student)?;
    let asked: Vec<&str> = session
        .turns
        .iter()
        .filter(|t| t.speaker == student)
        .map(|t| t.text.as_str())
        .collect();
    let material = lecture_material(lecture.vault, &session.sources)?;
    let excerpts = excerpts_from(&material, segment_of(session));
    let lines = lines_of(session);
    let packed = fit(&excerpts, &lines);
    let messages = student_messages(
        &persona,
        &packed.excerpts,
        packed.summary,
        &packed.turns,
        &asked,
    );
    model(&messages).map_err(model_error)
}
