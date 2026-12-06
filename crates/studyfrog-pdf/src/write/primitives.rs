//! Layout primitives and data structures produced by the pure layout engine.

pub use super::primitives_blocks::{
    LayoutCodeBlock, LayoutImage, LayoutQuoteBar, LayoutRule, LayoutTable, LayoutTableCell,
    LayoutTaskCheckbox,
};
pub use super::primitives_text::{LayoutHeading, StyledRun, TextLine};

/// Individual item placed on a page.
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutItem {
    /// Text line.
    Text(TextLine),
    /// Heading.
    Heading(LayoutHeading),
    /// Horizontal rule.
    Rule(LayoutRule),
    /// Quote vertical bar.
    QuoteBar(LayoutQuoteBar),
    /// Code block box and text.
    CodeBox(LayoutCodeBlock),
    /// Table grid and cells.
    Table(LayoutTable),
    /// Task list checkbox.
    TaskCheckbox(LayoutTaskCheckbox),
    /// Image placeholder box.
    Image(LayoutImage),
}

/// Single laid-out page containing positioned layout items.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutPage {
    /// 0-based page index.
    pub page_number: usize,
    /// Page width in points.
    pub width: f32,
    /// Page height in points.
    pub height: f32,
    /// Items placed on this page.
    pub items: Vec<LayoutItem>,
    /// Heading targets on this page: `(title, y)`.
    pub heading_destinations: Vec<(String, f32)>,
}

/// Outline entry for PDF document bookmarks.
#[derive(Debug, Clone, PartialEq)]
pub struct HeadingOutline {
    /// Plain title.
    pub title: String,
    /// Heading level (1..=6).
    pub level: u8,
    /// 0-based index of target page.
    pub page_index: usize,
    /// Vertical position from top of page in points.
    pub y: f32,
}

/// Full paginated document ready for serialization.
#[derive(Debug, Clone, PartialEq)]
pub struct PagedDocument {
    /// Pages in reading order.
    pub pages: Vec<LayoutPage>,
    /// Outline bookmarks collected from headings.
    pub headings: Vec<HeadingOutline>,
    /// Primary document title (if any).
    pub title: Option<String>,
}

/// Create an empty page for the given dimensions.
pub fn new_layout_page(page_number: usize, width: f32, height: f32) -> LayoutPage {
    LayoutPage {
        page_number,
        width,
        height,
        items: Vec::new(),
        heading_destinations: Vec::new(),
    }
}
