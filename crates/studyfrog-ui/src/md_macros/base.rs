//! The expansion type, the macro record and the `text` helper that the macros share.

/// What a macro writes in place of itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expansion {
    /// The Markdown.
    pub text: String,
    /// The selection afterwards, in characters from the start of `text`.
    pub select: (usize, usize),
    /// The macro needs lines of its own (a table, a code block, the contents).
    pub own_lines: bool,
    /// Open the picture chooser instead of writing text.
    pub picture: bool,
}

/// A macro: its name, how it is written, what it does, and the function that writes it.
#[derive(Debug, Clone, Copy)]
pub struct Macro {
    /// The name, lower case.
    pub name: &'static str,
    /// How to type it.
    pub usage: &'static str,
    /// What it writes.
    pub help: &'static str,
    /// The expansion for the argument after the colon, if there is one; `None` when the argument is not valid.
    pub expand: fn(Option<&str>) -> Option<Expansion>,
}

/// An expansion of `text` that selects the first occurrence of `select` in it, or the start when there is none.
pub(crate) fn text(text: &str, select: &str, own_lines: bool) -> Option<Expansion> {
    let start = text.find(select).map_or(0, |b| text[..b].chars().count());
    Some(Expansion {
        text: text.to_owned(),
        select: (start, start + select.chars().count()),
        own_lines,
        picture: false,
    })
}
