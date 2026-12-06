//! `name.pdf.notes.toml`, next to the PDF it belongs to: the highlights and notes the user made.
//! The PDF is never changed. Pages are 1-based in the file, rectangles are in points from the
//! top left, and each mark keeps the text it covers so a new revision of the PDF can be matched.

mod parse;
mod render;

pub use parse::parse_marks;
pub use render::render_marks;

/// What is added to the PDF's file name to get its notes file.
pub const MARKS_SUFFIX: &str = ".notes.toml";
/// Most marks one file may hold.
pub const MAX_MARKS: usize = 5000;
/// The colours a mark can have: name and RGB (0 to 1).
pub const MARK_COLORS: [(&str, [f32; 3]); 5] = [
    ("yellow", [1.0, 0.84, 0.0]),
    ("green", [0.4, 0.85, 0.4]),
    ("blue", [0.4, 0.7, 1.0]),
    ("pink", [1.0, 0.55, 0.75]),
    ("orange", [1.0, 0.65, 0.2]),
];

/// A highlight over text, or a note at a point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkKind {
    /// Text marked with a colour (and perhaps a note).
    Highlight,
    /// A note pinned to a point.
    Note,
}

/// A rectangle in points from the top left of the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkRect {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Width.
    pub width: f32,
    /// Height.
    pub height: f32,
}

/// One highlight or note.
#[derive(Debug, Clone, PartialEq)]
pub struct PdfMark {
    /// Unique in the file.
    pub id: u32,
    /// Page, 0-based here.
    pub page: usize,
    /// Highlight or note.
    pub kind: MarkKind,
    /// A name from [`MARK_COLORS`].
    pub color: String,
    /// Where it is on the page.
    pub rects: Vec<MarkRect>,
    /// The text a highlight covers.
    pub covered: String,
    /// What the user wrote.
    pub note: String,
}

/// The notes file that belongs to a PDF path.
pub fn marks_path(pdf: &str) -> String {
    format!("{pdf}{MARKS_SUFFIX}")
}

/// The RGB of a colour name, yellow for an unknown name.
pub fn mark_rgb(name: &str) -> [f32; 3] {
    MARK_COLORS
        .iter()
        .find(|(n, _)| *n == name)
        .map_or(MARK_COLORS[0].1, |(_, c)| *c)
}

/// The next free id.
pub fn next_mark_id(marks: &[PdfMark]) -> u32 {
    marks.iter().map(|m| m.id).max().map_or(1, |m| m + 1)
}

/// The page a mark is on now: its own page if the text it covers is still there, else the first page
/// that holds that text, else `None`. `pages` are the pages' plain texts.
pub fn relocate(mark: &PdfMark, pages: &[String]) -> Option<usize> {
    let squash = |s: &str| {
        s.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    let needle = squash(&mark.covered);
    if needle.is_empty() {
        return (mark.page < pages.len()).then_some(mark.page);
    }
    let holds = |i: usize| pages.get(i).is_some_and(|p| squash(p).contains(&needle));
    if holds(mark.page) {
        return Some(mark.page);
    }
    (0..pages.len()).find(|i| holds(*i))
}
