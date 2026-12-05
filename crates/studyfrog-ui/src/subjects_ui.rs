//! The teachers and subjects of the vault, edited on the settings screen. Pure.
use crate::effect::EffectVault;

use studyfrog_config::subjects::{Subject, SubjectBook, book_problem, without_unknown_teachers};

use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};

/// The book and the drafts of the two "add" forms.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SubjectsState {
    /// What is stored.
    pub book: SubjectBook,
    /// Why the stored file is not used, if so.
    pub error: Option<String>,
    /// The name typed for a new teacher.
    pub teacher_draft: String,
    /// The name typed for a new subject.
    pub subject_draft: String,
    /// The teacher chosen for the new subject.
    pub subject_teacher: Option<String>,
    /// Why the typed teacher cannot be added, shown under the field.
    pub teacher_error: Option<String>,
    /// Why the typed subject cannot be added, shown under the field.
    pub subject_error: Option<String>,
}

/// Messages of the subjects section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubjectsMsg {
    /// The stored book was read, or a save finished; carries the book and a reason it was not used.
    Loaded(Result<(SubjectBook, Option<String>), String>),
    /// The new teacher's name changed.
    TeacherDraft(String),
    /// Add the typed teacher.
    AddTeacher,
    /// Remove a teacher (their subjects keep existing without one).
    RemoveTeacher(String),
    /// The new subject's name changed.
    SubjectDraft(String),
    /// The teacher of the new subject changed.
    SubjectTeacher(Option<String>),
    /// Add the typed subject.
    AddSubject,
    /// Remove a subject.
    RemoveSubject(String),
    /// Give a subject another teacher.
    SetTeacher(String, Option<String>),
}

fn failed(state: &mut State, text: String) -> Vec<Effect> {
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text,
    });
    Vec::new()
}

/// Store a changed book. The state keeps the book it has until the save reads it back.
fn save(book: SubjectBook) -> Vec<Effect> {
    vec![Effect::Vault(EffectVault::SaveSubjects(book))]
}

/// Adds the typed teacher to the book and saves it. An empty name fails with a notice; a book that
/// does not validate keeps its problem on the teacher field.
fn add_teacher(state: &mut State) -> Vec<Effect> {
    let name = state.subjects.teacher_draft.trim().to_owned();
    if name.is_empty() {
        return failed(state, "Type the teacher's name first.".to_owned());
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
        return failed(state, "Type the subject's name first.".to_owned());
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

/// Handle the messages of the subjects section. The changes are applied in place by [`apply`].
pub fn update(state: State, msg: SubjectsMsg) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = apply(&mut state, msg);
    (state, fx)
}
