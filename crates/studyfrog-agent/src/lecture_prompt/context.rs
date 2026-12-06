//! The shared user-message body of the lecture prompts: material, summary and recent conversation.

use super::Line;

/// The shared user-message body: material, summary and recent conversation. Used by every builder
/// that reads the lecture, so each persona sees the same facts.
pub(crate) fn render_context(material: &[&str], summary: &str, turns: &[Line<'_>]) -> String {
    let mut out = String::from("Lecture material:\n");
    push_material(&mut out, material);
    out.push_str("\n\nSummary so far:\n");
    out.push_str(or_none(summary));
    out.push_str("\n\nRecent conversation:\n");
    push_lines(&mut out, turns);
    out
}

/// Appends the non-empty material parts, separated by rules, or a placeholder when there are none.
pub(super) fn push_material(out: &mut String, material: &[&str]) {
    let parts: Vec<&str> = material.iter().copied().filter(|m| !m.is_empty()).collect();
    if parts.is_empty() {
        out.push_str("(no material)");
    } else {
        out.push_str(&parts.join("\n---\n"));
    }
}

/// Appends one `speaker: text` line per turn, or a placeholder when there are none.
pub(super) fn push_lines(out: &mut String, turns: &[Line<'_>]) {
    if turns.is_empty() {
        out.push_str("(none yet)");
    }
    for (i, t) in turns.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(t.speaker);
        out.push_str(": ");
        out.push_str(t.text);
    }
}

/// The text itself, or a placeholder when it is blank.
pub(super) fn or_none(text: &str) -> &str {
    if text.trim().is_empty() {
        "(none yet)"
    } else {
        text
    }
}
