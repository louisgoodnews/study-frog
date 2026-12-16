//! The change a save makes to a book: a subject whose teacher is not listed loses the teacher.

use super::model::{Subject, SubjectBook};

/// The book with every subject's teacher cleared when that teacher is not in the list, as a save does.
pub fn without_unknown_teachers(book: &SubjectBook) -> SubjectBook {
    let subjects = book
        .subjects
        .iter()
        .map(|s| Subject {
            name: s.name.clone(),
            teacher: s.teacher.clone().filter(|t| book.teachers.contains(t)),
        })
        .collect();
    SubjectBook {
        teachers: book.teachers.clone(),
        subjects,
    }
}
