//! Writing `subjects.toml`: TOML basic strings, and the file text for a whole book.

use super::model::SubjectBook;

/// A TOML basic string.
pub(crate) fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The file text for a book.
pub fn render_subjects(book: &SubjectBook) -> String {
    let mut out = String::from("# Teachers and subjects of this vault (edited in StudyFrog).\n");
    for t in &book.teachers {
        out.push_str(&format!("\n[[teacher]]\nname = {}\n", quoted(t)));
    }
    for s in &book.subjects {
        out.push_str(&format!("\n[[subject]]\nname = {}\n", quoted(&s.name)));
        if let Some(t) = &s.teacher {
            out.push_str(&format!("teacher = {}\n", quoted(t)));
        }
    }
    out
}
