//! Converting the handwriting of a PDF page into a reviewed Markdown note (STORY-0267, step 1).

use studyfrog_service::session::VaultInfo;
use studyfrog_slm::recogniser::RecogniseError;

/// Where the reading of the handwriting by the model stands. Typing is always possible; a reading only fills an
/// empty text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// The model is reading the page.
    Busy,
    /// The model read text, which the person checks before saving.
    Read,
    /// The model read no text on this page.
    Blank,
    /// No model is installed; the text is typed by hand.
    NoModel,
    /// The model is not approved (no hash, or a hash that differs); the text is typed by hand.
    NotApproved,
    /// The model failed while reading; the text is typed by hand.
    Failed,
    /// The model read text, but the person had typed text already, which is kept.
    Kept,
}

/// The review of one page's handwriting, open until it is saved or cancelled.
#[derive(Debug, Clone, PartialEq)]
pub struct Review {
    /// The page the handwriting is on (0-based).
    pub page: usize,
    /// The Markdown text, typed by the person or read by the model.
    pub text: String,
    /// A note is being written.
    pub busy: bool,
    /// Where the reading of the page stands.
    pub reading: Reading,
    /// Name of the recogniser that produced `text`, if any.
    pub recogniser: Option<String>,
}

/// Maps a failed reading to what the review shows for it.
pub fn reading_of(error: &RecogniseError) -> Reading {
    match error {
        RecogniseError::ModelMissing(_) => Reading::NoModel,
        RecogniseError::ModelNotApproved => Reading::NotApproved,
        RecogniseError::NoInk => Reading::Blank,
        RecogniseError::Failed(_) => Reading::Failed,
    }
}

/// The request sent to the worker.
#[derive(Debug, Clone, PartialEq)]
pub struct ReviewJob {
    /// Vault-relative path of the PDF.
    pub path: String,
    /// The page (0-based).
    pub page: usize,
    /// The text to save.
    pub text: String,
    /// The stack folder.
    pub folder: String,
    /// Name of the recogniser that produced the text, if any.
    pub recogniser: Option<String>,
}

/// The vault as it is now and the new note's path, or why not.
pub type ReviewMade = Result<Box<(VaultInfo, String)>, String>;

/// Changes to the review.
#[derive(Debug, Clone, PartialEq)]
pub enum ReviewMsg {
    /// Open the review for the shown page's handwriting.
    Open,
    /// Open the review for the selected strokes on the shown page.
    OpenSelection,
    /// The text changed.
    Text(String),
    /// Write the note in the chosen stack.
    Save,
    /// Close the review; nothing is written.
    Cancel,
    /// The note was written, or not.
    Saved(ReviewMade),
    /// The model read the page or selection as `(text, recogniser_name)`, or could not.
    Recognised(Result<(String, String), RecogniseError>),
}
