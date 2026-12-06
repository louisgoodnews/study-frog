//! Rules, quote bars, code boxes, tables, checkboxes and images placed on a page.

use super::palette::Rgb;
use super::primitives_text::TextLine;

/// A horizontal dividing rule.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutRule {
    /// Left position.
    pub x: f32,
    /// Top position.
    pub y: f32,
    /// Width in points.
    pub width: f32,
    /// Stroke thickness in points.
    pub thickness: f32,
}

/// Left vertical decorative quote bar.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutQuoteBar {
    /// Left position.
    pub x: f32,
    /// Top position.
    pub y: f32,
    /// Bar width.
    pub width: f32,
    /// Bar height.
    pub height: f32,
    /// Stroke/fill color.
    pub color: Rgb,
}

/// A laid-out code block container with lines.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutCodeBlock {
    /// Left position.
    pub x: f32,
    /// Top position.
    pub y: f32,
    /// Width in points.
    pub width: f32,
    /// Height in points.
    pub height: f32,
    /// Code lines inside the box.
    pub lines: Vec<TextLine>,
    /// Language info string.
    pub lang: String,
    /// Whether this block continues from a previous page.
    pub continued: bool,
}

/// A single cell in a laid-out table.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutTableCell {
    /// Left position.
    pub x: f32,
    /// Top position.
    pub y: f32,
    /// Width.
    pub width: f32,
    /// Height.
    pub height: f32,
    /// Lines inside this cell.
    pub lines: Vec<TextLine>,
    /// Whether this cell is part of the table header.
    pub is_header: bool,
    /// Cell background fill color.
    pub bg_color: Option<Rgb>,
}

/// A laid-out table grid.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutTable {
    /// Left position.
    pub x: f32,
    /// Top position.
    pub y: f32,
    /// Total width.
    pub width: f32,
    /// Total height.
    pub height: f32,
    /// Cells in the table.
    pub cells: Vec<LayoutTableCell>,
}

/// A square task list checkbox.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutTaskCheckbox {
    /// Left position.
    pub x: f32,
    /// Top position.
    pub y: f32,
    /// Size (width and height) of the box.
    pub size: f32,
    /// Whether checked.
    pub checked: bool,
}

/// Image placeholder box.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutImage {
    /// Left position.
    pub x: f32,
    /// Top position.
    pub y: f32,
    /// Width.
    pub width: f32,
    /// Height.
    pub height: f32,
    /// Alt text description.
    pub alt: String,
    /// Asset or vault relative path.
    pub path: String,
}
