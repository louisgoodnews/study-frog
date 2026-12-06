//! Writing the notes file: the TOML text of each mark, in page order.

use super::{MarkKind, PdfMark};

/// A TOML basic string that keeps line breaks.
fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The TOML text of one mark.
fn render_mark(m: &PdfMark) -> String {
    let kind = if m.kind == MarkKind::Note {
        "note"
    } else {
        "highlight"
    };
    let rects: Vec<String> = m
        .rects
        .iter()
        .map(|r| format!("[{}, {}, {}, {}]", r.x, r.y, r.width, r.height))
        .collect();
    let mut out = format!(
        "\n[[mark]]\nid = {}\npage = {}\nkind = \"{kind}\"\ncolor = \"{}\"\nrects = [{}]\n",
        m.id,
        m.page + 1,
        m.color,
        rects.join(", ")
    );
    if !m.covered.is_empty() {
        out.push_str(&format!("text = {}\n", quoted(&m.covered)));
    }
    if !m.note.is_empty() {
        out.push_str(&format!("note = {}\n", quoted(&m.note)));
    }
    out
}

/// The file text for a list of marks, in page order.
pub fn render_marks(marks: &[PdfMark]) -> String {
    let mut sorted: Vec<&PdfMark> = marks.iter().collect();
    sorted.sort_by_key(|m| (m.page, m.id));
    let mut out = String::from(
        "# Highlights and notes for the PDF next to this file (edited in StudyFrog).\n",
    );
    sorted
        .into_iter()
        .for_each(|m| out.push_str(&render_mark(m)));
    out
}
