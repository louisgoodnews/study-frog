//! The teachers and subjects of the vault, edited on the settings screen. Pure.

pub mod apply;

use studyfrog_config::subjects::SubjectBook;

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

/// Shows an error notice with the text and returns no effects.
fn failed(state: &mut State, text: String) -> Vec<Effect> {
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text,
    });
    Vec::new()
}

/// Handle the messages of the subjects section. The changes are applied in place by [`apply::apply`].
pub fn update(state: &mut State, msg: SubjectsMsg) -> Vec<Effect> {
    apply::apply(state, msg)
}
