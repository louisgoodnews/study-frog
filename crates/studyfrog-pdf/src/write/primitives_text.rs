//! Styled text runs, text lines and headings produced by the layout engine.

use studyfrog_md::blocks::Link;

use super::palette::Rgb;

/// A styled run of text with uniform formatting, font, and link.
#[derive(Debug, Clone, PartialEq)]
pub struct StyledRun {
    /// Text content of this run.
    pub text: String,
    /// Strong emphasis.
    pub bold: bool,
    /// Emphasis.
    pub italic: bool,
    /// Underline.
    pub underline: bool,
    /// Strikethrough.
    pub strike: bool,
    /// Monospace inline code.
    pub code: bool,
    /// Text color.
    pub color: Rgb,
    /// Font size in points.
    pub font_size: f32,
    /// Measured width in points.
    pub width: f32,
    /// Target link if this run is clickable.
    pub link: Option<Link>,
}

/// A horizontal line of styled text runs at a specific `(x, y)` on the page.
#[derive(Debug, Clone, PartialEq)]
pub struct TextLine {
    /// Horizontal position of the line from page left.
    pub x: f32,
    /// Vertical position of the line top from page top.
    pub y: f32,
    /// Runs making up this line.
    pub runs: Vec<StyledRun>,
    /// Line height in points.
    pub height: f32,
    /// Baseline offset from top of line in points.
    pub baseline: f32,
}

/// A laid-out heading.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutHeading {
    /// Heading level (1..=6).
    pub level: u8,
    /// Plain title string for bookmarks/outlines.
    pub title: String,
    /// The formatted text line.
    pub line: TextLine,
}
