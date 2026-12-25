//! Applies the subjects messages to the state in place, and the add and save steps they use.

use studyfrog_config::subjects::{Subject, SubjectBook, book_problem, without_unknown_teachers};

use crate::effect::{Effect, EffectVault};
use crate::model::ui_language::label;
use crate::state::State;

use super::{SubjectsMsg, failed};

/// Store a changed book. The state keeps the book it has until the save reads it back.
fn save(book: SubjectBook) -> Vec<Effect> {
    vec![Effect::Vault(EffectVault::SaveSubjects(book))]
}

/// Adds the typed teacher to the book and saves it. An empty name fails with a notice; a book that
/// does not validate keeps its problem on the teacher field.
fn add_teacher(state: &mut State) -> Vec<Effect> {
    let name = state.subjects.teacher_draft.trim().to_owned();
    if name.is_empty() {
        let text = label(&state.lang, "ui-modals-subjects-need-teacher").into_owned();
        return failed(state, text);
    }
    let mut book = state.subjects.book.clone();
    book.teachers.push(name);
    if let Some(why) = book_problem(&book) {
        state.subjects.teacher_error = Some(why);
        return Vec::new();
    }
    state.subjects.teacher_draft = String::new();
    state.subjects.teacher_error = None;
    save(book)
}

/// Adds the typed subject, with its chosen teacher, to the book and saves it. An empty name fails with
/// a notice; a book that does not validate keeps its problem on the subject field.
fn add_subject(state: &mut State) -> Vec<Effect> {
    let name = state.subjects.subject_draft.trim().to_owned();
    if name.is_empty() {
        let text = label(&state.lang, "ui-modals-subjects-need-subject").into_owned();
        return failed(state, text);
    }
    let mut book = state.subjects.book.clone();
    book.subjects.push(Subject {
        name,
        teacher: state.subjects.subject_teacher.clone(),
    });
    if let Some(why) = book_problem(&without_unknown_teachers(&book)) {
        state.subjects.subject_error = Some(why);
        return Vec::new();
    }
    state.subjects.subject_draft = String::new();
    state.subjects.subject_error = None;
    save(book)
}

/// Applies one subjects message to the state in place and returns its effects.
pub fn apply(state: &mut State, msg: SubjectsMsg) -> Vec<Effect> {
    match msg {
        SubjectsMsg::Loaded(Ok((book, error))) => {
            state.subjects.book = book;
            state.subjects.error = error;
            Vec::new()
        }
        SubjectsMsg::Loaded(Err(e)) => failed(state, e),
        SubjectsMsg::TeacherDraft(t) => {
            state.subjects.teacher_draft = t;
            state.subjects.teacher_error = None;
            Vec::new()
        }
        SubjectsMsg::SubjectDraft(t) => {
            state.subjects.subject_draft = t;
            state.subjects.subject_error = None;
            Vec::new()
        }
        SubjectsMsg::SubjectTeacher(t) => {
            state.subjects.subject_teacher = t;
            Vec::new()
        }
        SubjectsMsg::AddTeacher => add_teacher(state),
        SubjectsMsg::RemoveTeacher(name) => {
            let mut book = state.subjects.book.clone();
            book.teachers.retain(|t| *t != name);
            save(book)
        }
        SubjectsMsg::AddSubject => add_subject(state),
        SubjectsMsg::RemoveSubject(name) => {
            let mut book = state.subjects.book.clone();
            book.subjects.retain(|x| x.name != name);
            save(book)
        }
        SubjectsMsg::SetTeacher(name, teacher) => {
            let mut book = state.subjects.book.clone();
            if let Some(x) = book.subjects.iter_mut().find(|x| x.name == name) {
                x.teacher = teacher;
            }
            save(book)
        }
    }
}
