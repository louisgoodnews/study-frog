//! One simulated teammate's contribution: asked from the group thread as it is now, then stored as a
//! chat turn of that student.

use studyfrog_agent::lecture_teammate::teammate_messages;
use studyfrog_core::classroom::ClassroomSession;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;

use super::work::{group_work, thread_of};
use crate::classroom_context::{Lecture, load, model_error};
use crate::classroom_model::Model;
use crate::classroom_turns::store_turn;
use crate::session::ServiceError;

/// One teammate's contribution: asked from the thread as it is now, then stored.
pub(super) fn contribute(
    lecture: &Lecture<'_>,
    model: &mut Model<'_>,
    at: UnixMs,
    assignment: Uid,
    group: usize,
    student: usize,
) -> Result<String, ServiceError> {
    let mut session = load(lecture)?;
    let text = ask_teammate(&session, model, assignment, group, student)?;
    store_turn(lecture, &mut session, student, at, &text)?;
    Ok(text.trim().to_owned())
}

/// Asks the model for one teammate's next turn, from the group's task and the thread as it is now.
fn ask_teammate(
    session: &ClassroomSession,
    model: &mut Model<'_>,
    assignment: Uid,
    group: usize,
    student: usize,
) -> Result<String, ServiceError> {
    let work = group_work(session, assignment, group)?;
    let persona = crate::classroom_context::persona_of(session, student)?;
    let thread = thread_of(session, &work.members);
    let messages = teammate_messages(&persona, work.title, work.prompt, &thread);
    model(&messages).map_err(model_error)
}
