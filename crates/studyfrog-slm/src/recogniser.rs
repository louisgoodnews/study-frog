//! The recogniser boundary (ADR 0018, DEC-0095): one text line in, its text out. The first implementation is the
//! German TrOCR model run by candle in `studyfrog-candle`; manual text entry is the fallback when no recogniser
//! runs. The input form is plain data, so the boundary needs no settings or ink crate.

/// One point in page coordinates: points from the top left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InputPoint {
    /// Distance from the left edge, in points.
    pub x: f32,
    /// Distance from the top edge, in points.
    pub y: f32,
}

/// One stroke: its points in the order they were drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStroke {
    /// The points, in drawing order.
    pub points: Vec<InputPoint>,
}

/// One text line: its strokes in the order they were drawn.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InputLine {
    /// The strokes of the line.
    pub strokes: Vec<InputStroke>,
}

/// Why a line could not be read. Only the developer sees the detail; the UI shows its own catalogue text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecogniseError {
    /// The model folder is not configured, or a file the model needs is missing. Carries the path or reason.
    ModelMissing(String),
    /// The weights file has no approved SHA-256, or its hash differs from the approved one.
    ModelNotApproved,
    /// The line has no ink to read.
    NoInk,
    /// The model failed while reading; carries the cause.
    Failed(String),
}

impl std::fmt::Display for RecogniseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ModelMissing(detail) => write!(f, "model missing: {detail}"),
            Self::ModelNotApproved => write!(f, "model not approved: no matching SHA-256"),
            Self::NoInk => write!(f, "no ink on the line"),
            Self::Failed(cause) => write!(f, "recognition failed: {cause}"),
        }
    }
}

impl std::error::Error for RecogniseError {}

/// Reads one line of handwriting into text. Implementations hold their model and run on a worker thread.
pub trait Recogniser {
    /// The recogniser's name, as recorded with the note.
    fn name(&self) -> &str;
    /// The text of one line. Empty text is allowed; the caller drops it.
    fn recognise_line(&self, line: &InputLine) -> Result<String, RecogniseError>;
}
