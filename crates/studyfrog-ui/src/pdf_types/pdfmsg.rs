use super::*;

/// Changes to the viewer.
#[derive(Debug, Clone, PartialEq)]
pub enum PdfMsg {
    /// Open the PDF at this vault-relative path, at a page (0-based).
    Open(String, usize),
    /// Opened: its structure, or why not.
    Opened(String, Result<Box<PdfInfo>, String>),
    /// Leave the viewer.
    Close,
    /// Go to a page (0-based).
    GoTo(usize),
    /// The next page.
    Next,
    /// The previous page.
    Previous,
    /// Zoom in one step.
    ZoomIn,
    /// Zoom out one step.
    ZoomOut,
    /// Set the zoom.
    SetZoom(Zoom),
    /// The view needs this picture.
    Need(PageKey),
    /// The view drew these pictures, which had fallen into the older half of the cache.
    Used(Vec<PageKey>),
    /// A picture was drawn, or could not be.
    Rendered(String, PageKey, Result<Arc<Pixels>, String>),
    /// The words of a page arrived.
    TextLoaded(String, usize, Result<Arc<PageText>, String>),
    /// The search box changed.
    Query(String),
    /// The pages a query was found on.
    Found(String, String, Result<Vec<usize>, String>),
    /// The next page with a hit, wrapping round.
    NextHit,
    /// The previous page with a hit, wrapping round.
    PreviousHit,
    /// Select these words of the shown page.
    Select(Vec<usize>),
    /// Show another side panel.
    ShowSide(Side),
    /// The pages without text arrived.
    Scanned(String, Result<Vec<usize>, String>),
    /// Highlights and notes.
    Marks(crate::pdf_mark_types::MarkMsg),
    /// Strokes written on the page.
    Ink(crate::pdf_ui::ink_types::InkMsg),
    /// The PDFs in the library list.
    Library(crate::pdf_library_types::LibraryMsg),
    /// A link on the page was clicked.
    Link(crate::pdf_link_types::LinkMsg),
    /// A card or question being written.
    Draft(crate::pdf_draft_types::DraftMsg),
    /// Converting handwriting into a reviewed note.
    Review(crate::pdf_ui::review_types::ReviewMsg),
    /// Making notes from the text.
    Extract(crate::pdf_extract_types::ExtractMsg),
    /// Rearranging into a new file.
    Arrange(crate::pdf_arrange_types::ArrangeMsg),
    /// Exporting notes or stacks to PDF.
    Export(crate::pdf_export_types::PdfExportMsg),
    /// Open a crop anchor in split-screen PDF viewer.
    OpenCrop(studyfrog_pdf::crop::PdfCropAnchor),
    /// Close the split-screen PDF pane.
    CloseSplit,
    /// Set the split pane ratio.
    SetSplitRatio(f32),
}

/// Split-view state for side-by-side PDF navigation and coordinate highlight.
#[derive(Debug, Clone, PartialEq)]
pub struct SplitPdfView {
    /// Whether the split pane is currently active.
    pub active: bool,
    /// The target crop anchor to highlight, if any.
    pub anchor: Option<studyfrog_pdf::crop::PdfCropAnchor>,
    /// Ratio of the window given to the left primary pane (0.2 to 0.8, default 0.5).
    pub split_ratio: f32,
    /// Seconds on monotonic clock when the jump was triggered, for pulsing highlight.
    pub flash_start_now: f64,
}

/// Create default `SplitPdfView`.
pub fn split_pdf_default() -> SplitPdfView {
    SplitPdfView {
        active: false,
        anchor: None,
        split_ratio: 0.5,
        flash_start_now: 0.0,
    }
}

impl Default for SplitPdfView {
    fn default() -> Self {
        split_pdf_default()
    }
}
