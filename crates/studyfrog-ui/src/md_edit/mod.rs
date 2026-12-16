//! Markdown editing commands: what the toolbar buttons do to the text and the selection. Positions
//! are character indices, as in egui's text cursor. Pure.

mod inline;
mod lines;

use studyfrog_md::hue::{Hue, span_open};

use inline::wrap;
pub(crate) use inline::clamp;
use lines::prefix_lines;

/// A formatting command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    /// `**bold**`
    Bold,
    /// `*italic*`
    Italic,
    /// `` `code` ``
    Code,
    /// `[[wikilink]]`
    WikiLink,
    /// `[text](url)`
    Link,
    /// `![alt](path)`
    Image,
    /// `## ` at the start of the lines.
    Heading,
    /// `- ` at the start of the lines.
    Bullet,
    /// `1. ` at the start of the lines.
    Numbered,
    /// `> ` at the start of the lines.
    Quote,
    /// A horizontal rule on its own line.
    Rule,
    /// `~~strikethrough~~`
    Strike,
    /// `<u>underline</u>`
    Underline,
    /// A coloured span.
    Color(Hue),
    /// A small pipe table on its own lines.
    Table,
    /// A cloze gap `{{cN::...}}`: the next number, or the last one used when `true`.
    Cloze(bool),
}

/// The text and the selection (start, end) after a command.
pub type Edited = (String, (usize, usize));

/// Apply `cmd` to `text` with the selection `(start, end)` (equal when nothing is selected).
pub fn apply_cmd(text: &str, sel: (usize, usize), cmd: Cmd) -> Edited {
    let chars: Vec<char> = text.chars().collect();
    match cmd {
        Cmd::Bold => wrap(&chars, sel, ("**", "**"), "bold"),
        Cmd::Italic => wrap(&chars, sel, ("*", "*"), "italic"),
        Cmd::Code => wrap(&chars, sel, ("`", "`"), "code"),
        Cmd::WikiLink => wrap(&chars, sel, ("[[", "]]"), "note title"),
        Cmd::Link => {
            let (text, (_, end)) = wrap(&chars, sel, ("[", "](https://)"), "text");
            (text, (end + 2, end + 10))
        }
        Cmd::Image => wrap(&chars, sel, ("![", "](image.png)"), "description"),
        Cmd::Heading => prefix_lines(&chars, sel, "## ", false),
        Cmd::Bullet => prefix_lines(&chars, sel, "- ", false),
        Cmd::Numbered => prefix_lines(&chars, sel, "1. ", true),
        Cmd::Quote => prefix_lines(&chars, sel, "> ", false),
        Cmd::Strike => wrap(&chars, sel, ("~~", "~~"), "struck out"),
        Cmd::Underline => wrap(&chars, sel, ("<u>", "</u>"), "underlined"),
        Cmd::Color(hue) => wrap(&chars, sel, (&span_open(hue), "</span>"), "coloured"),
        Cmd::Table => crate::md_edit_table::insert(&chars, sel),
        Cmd::Cloze(same) => {
            let n = if same {
                studyfrog_md::cloze::last_cloze_index(text)
            } else {
                studyfrog_md::cloze::next_cloze_index(text)
            };
            wrap(&chars, sel, (&format!("{{{{c{n}::"), "}}"), "answer")
        }
        Cmd::Rule => {
            let (a, b) = clamp(&chars, sel);
            let head: String = chars[..a].iter().collect();
            let tail: String = chars[b..].iter().collect();
            let lead = if head.is_empty() || head.ends_with('\n') {
                ""
            } else {
                "\n"
            };
            let end = a + lead.len() + 4;
            (format!("{head}{lead}---\n{tail}"), (end, end))
        }
    }
}
