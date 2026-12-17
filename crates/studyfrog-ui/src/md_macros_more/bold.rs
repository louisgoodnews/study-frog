use super::*;

/// Bold text formatting.
pub fn bold(arg: Option<&str>) -> Option<Expansion> {
    let content = arg.unwrap_or("bold text").trim();
    let content = if content.is_empty() {
        "bold text"
    } else {
        content
    };
    let s = content.trim_matches('"');
    text(&format!("**{s}**"), s, false)
}

/// Italic text formatting.
pub fn italic(arg: Option<&str>) -> Option<Expansion> {
    let content = arg.unwrap_or("italic text").trim();
    let content = if content.is_empty() {
        "italic text"
    } else {
        content
    };
    let s = content.trim_matches('"');
    text(&format!("*{s}*"), s, false)
}

/// Mermaid graph template.
pub fn graph(arg: Option<&str>) -> Option<Expansion> {
    let data = arg.unwrap_or("Topic").trim();
    let data = if data.is_empty() { "Topic" } else { data };
    text(
        &format!("```mermaid\ngraph LR\n    A[{data}] --> B\n```"),
        data,
        true,
    )
}
