//! Classroom use cases (STORY-0209, TASK-0290): start a session from vault material, advance the
//! lecture by one segment, have a simulated student ask a question, and handle a message from the
//! user. Each turn is written to the store as soon as it exists, before the next one is generated.
//! Every use case checks provider consent before any vault text is sent.

use studyfrog_agent::lecture_prompt::TeacherMove;
use studyfrog_core::classroom::{ClassroomSession, Participant, SourceRef};
use studyfrog_core::classroom_ops::{add_source, append_turn, new_session};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::compose_ulid;
use studyfrog_store::classroom_store::save_session;

use crate::classroom_context::{Lecture, classroom_error, is_kind, load, persist};
use crate::classroom_material::lecture_material;
use crate::classroom_model::{Model, check_consent};
use crate::create::IdSource;
use crate::session::{ServiceError, VaultSession};

mod student;
mod teacher;

use student::student_question;
use teacher::teacher_reply;

/// Creates a session grounded in `sources` (stacks, notes or lecture PDFs) and stores it. The id and
/// the creation time come from `ids`. Refused when the sources hold no text to teach from, or when
/// the participants have no teacher. No model is called.
pub fn start_session(
    vault: &VaultSession,
    ids: IdSource,
    title: &str,
    sources: &[SourceRef],
    participants: Vec<Participant>,
) -> Result<Uid, ServiceError> {
    if lecture_material(vault, sources)?.is_empty() {
        return Err(ServiceError::Invalid(
            "the chosen sources hold no text to teach from".to_owned(),
        ));
    }
    let id = compose_ulid(ids.now_ms, ids.random);
    let created = i64::try_from(ids.now_ms).unwrap_or(i64::MAX);
    let mut session =
        new_session(id, title, UnixMs(created), participants).map_err(classroom_error)?;
    for source in sources {
        add_source(&mut session, *source).map_err(classroom_error)?;
    }
    save_session(&vault.conn, &session).map_err(ServiceError::Store)?;
    Ok(id)
}

/// The teacher explains the next lecture segment, building on the conversation so far. The reply is
/// stored as a teacher turn and returned.
pub fn advance_segment(
    lecture: &Lecture<'_>,
    model: &mut Model<'_>,
    at: UnixMs,
) -> Result<String, ServiceError> {
    teacher_reply(lecture, model, at, TeacherMove::NextSegment)
}

/// A simulated student asks one question about the material, and the teacher answers it. Both turns
/// are stored. Returns the question and the answer.
pub fn simulated_question(
    lecture: &Lecture<'_>,
    model: &mut Model<'_>,
    at: UnixMs,
    student: usize,
) -> Result<(String, String), ServiceError> {
    let question = student_question(lecture, model, at, student)?;
    let answer = teacher_reply(lecture, model, at, TeacherMove::AnswerQuestion)?;
    Ok((question, answer))
}

/// The user says something (a question or an interjection). The user's turn is stored first, then the
/// teacher answers it from the material. Returns the teacher's answer.
pub fn user_message(
    lecture: &Lecture<'_>,
    model: &mut Model<'_>,
    at: UnixMs,
    user: usize,
    text: &str,
) -> Result<String, ServiceError> {
    check_consent(lecture.provider)?;
    let mut session = load(lecture)?;
    if !is_kind(&session, user, |p| matches!(p, Participant::User { .. })) {
        return Err(ServiceError::Invalid(
            "only the user can send a message".to_owned(),
        ));
    }
    store_turn(lecture, &mut session, user, at, text)?;
    teacher_reply(lecture, model, at, TeacherMove::AnswerQuestion)
}

/// Appends a turn to the in-memory session and writes the session to the store.
pub(crate) fn store_turn(
    lecture: &Lecture<'_>,
    session: &mut ClassroomSession,
    speaker: usize,
    at: UnixMs,
    text: &str,
) -> Result<(), ServiceError> {
    append_turn(session, speaker, at, text.trim()).map_err(classroom_error)?;
    persist(lecture, session)
}
