//! `name.pdf.ink.toml`, next to the PDF it belongs to: the strokes the user wrote on its pages. The PDF
//! is never changed. Pages are 1-based in the file; points are in points from the top left of the page,
//! the same rule as the marks file, so a stroke stays in place when the zoom changes.

use crate::pdf_ink_pointer::PointerKind;

mod parse;
mod render;

pub use parse::parse_ink;
pub use render::render_ink;

/// What is added to the PDF's file name to get its ink file.
pub const INK_SUFFIX: &str = ".ink.toml";
/// The only version of the file this build reads and writes.
pub const INK_VERSION: u32 = 1;
/// Most strokes one file may hold.
pub const MAX_STROKES: usize = 5000;
/// Most strokes one page may hold.
pub const MAX_STROKES_PER_PAGE: usize = 500;
/// Most points one stroke may hold.
pub const MAX_POINTS: usize = 2000;
/// Widest stroke, in points.
pub const MAX_WIDTH: f32 = 20.0;
/// The colours a stroke can have.
pub const INK_COLORS: [&str; 3] = ["black", "blue", "red"];
/// The colour and width of a new stroke.
pub const DEFAULT_INK_COLOR: &str = "black";
/// Width of a new stroke, in points.
pub const DEFAULT_INK_WIDTH: f32 = 1.5;

/// One point of a stroke: x and y in points from the top left, and the milliseconds since the stroke began
/// when they were recorded.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InkPoint {
    /// Distance from the left edge, in points.
    pub x: f32,
    /// Distance from the top edge, in points.
    pub y: f32,
    /// Milliseconds since the stroke began, when recorded.
    pub ms: Option<u32>,
}

/// One stroke drawn on one page.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    /// Unique in the file.
    pub id: u32,
    /// Page, 0-based here.
    pub page: usize,
    /// A name from [`INK_COLORS`].
    pub color: String,
    /// Line width, in points.
    pub width: f32,
    /// The points in the order they were drawn.
    pub points: Vec<InkPoint>,
    /// What drew the stroke; `None` for a stroke written before this was recorded.
    pub pointer: Option<PointerKind>,
}

/// A whole ink file.
#[derive(Debug, Clone, PartialEq)]
pub struct InkFile {
    /// SHA-256 (hex) of the PDF the strokes were written on; empty when not known.
    pub pdf_sha256: String,
    /// Pages the PDF had when the strokes were written.
    pub pdf_pages: usize,
    /// All strokes.
    pub strokes: Vec<Stroke>,
}

/// The ink file that belongs to a PDF path.
pub fn ink_path(pdf: &str) -> String {
    format!("{pdf}{INK_SUFFIX}")
}
