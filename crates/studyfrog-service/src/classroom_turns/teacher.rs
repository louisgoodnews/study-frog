//! The teacher's turns in a classroom session: the teacher's reply to the lecture so far, built from
//! the material, then stored as a turn of the teacher.

use studyfrog_agent::lecture_prompt::{TeacherMove, teacher_messages};
use studyfrog_core::classroom::ClassroomSession;
use studyfrog_core::classroom_ops::participant_name;
use studyfrog_core::time::UnixMs;

use super::store_turn;
use crate::classroom_context::{
    Lecture, classroom_error, excerpts_from, fit, lines_of, load, model_error, segment_of,
    teacher_index,
};
use crate::classroom_material::lecture_material;
use crate::classroom_model::{Model, check_consent};
use crate::session::ServiceError;

/// Asks the teacher for one turn of `step`, stores it and returns it.
pub(super) fn teacher_reply(
    lecture: &Lecture<'_>,
    model: &mut Model<'_>,
    at: UnixMs,
    step: TeacherMove,
) -> Result<String, ServiceError> {
    check_consent(lecture.provider)?;
    let mut session = load(lecture)?;
    let teacher = teacher_index(&session)
        .ok_or_else(|| classroom_error(studyfrog_core::classroom::ClassroomError::NoTeacher))?;
    let reply = ask_teacher(lecture, &session, model, step)?;
    store_turn(lecture, &mut session, teacher, at, &reply)?;
    Ok(reply)
}

/// Builds the teacher's prompt from the current segment and the recent lines, and returns the reply.
fn ask_teacher(
    lecture: &Lecture<'_>,
    session: &ClassroomSession,
    model: &mut Model<'_>,
    step: TeacherMove,
) -> Result<String, ServiceError> {
    let material = lecture_material(lecture.vault, &session.sources)?;
    let excerpts = excerpts_from(&material, segment_of(session));
    let lines = lines_of(session);
    let packed = fit(&excerpts, &lines);
    let teacher = teacher_index(session).and_then(|i| session.participants.get(i));
    let name = teacher.map_or("the teacher", participant_name);
    let messages = teacher_messages(name, &packed.excerpts, packed.summary, &packed.turns, step);
    model(&messages).map_err(model_error)
}
