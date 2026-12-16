//! Checks on a book before it is used: names that are blank or repeated, and subjects whose teacher is unknown.

use std::collections::HashSet;

use super::model::SubjectBook;

/// Why a book cannot be used, in words; `None` when it is fine.
pub fn book_problem(book: &SubjectBook) -> Option<String> {
    let blank = |s: &str| s.trim().is_empty() || s.chars().any(char::is_control);
    let mut seen = HashSet::new();
    for t in &book.teachers {
        if blank(t) {
            return Some("a teacher's name must be one line and not empty".to_owned());
        }
        if !seen.insert(t.to_lowercase()) {
            return Some(format!("the teacher \"{t}\" is listed twice"));
        }
    }
    let mut names = HashSet::new();
    for s in &book.subjects {
        if blank(&s.name) {
            return Some("a subject's name must be one line and not empty".to_owned());
        }
        if !names.insert(s.name.to_lowercase()) {
            return Some(format!("the subject \"{}\" is listed twice", s.name));
        }
        let unknown = s.teacher.as_ref().filter(|t| !book.teachers.contains(t));
        if let Some(t) = unknown {
            return Some(format!(
                "the subject \"{}\" has an unknown teacher \"{t}\"",
                s.name
            ));
        }
    }
    None
}
