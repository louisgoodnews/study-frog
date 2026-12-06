//! Options of the layout pass: page geometry, title, author, footer and body text size.

use super::geometry::{PageGeometry, PageSize, default_geometry};

/// Configuration options for document layout.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutOptions {
    /// Page geometry (margins, paper size).
    pub geometry: PageGeometry,
    /// Document title for running headers and metadata.
    pub title: Option<String>,
    /// Document author.
    pub author: Option<String>,
    /// Vault name or sub-label for running footer.
    pub vault_name: Option<String>,
    /// Whether to print page numbers in running footers.
    pub page_numbers: bool,
    /// Base font size in points for body text.
    pub font_size: f32,
}

/// Default layout options for A4 paper.
pub fn default_layout_options() -> LayoutOptions {
    LayoutOptions {
        geometry: default_geometry(PageSize::A4),
        title: None,
        author: Some("StudyFrog".to_string()),
        vault_name: None,
        page_numbers: true,
        font_size: 10.0,
    }
}
