//! Converting the handwriting of a PDF page into a reviewed Markdown note (STORY-0267, step 1).

use studyfrog_service::session::VaultInfo;

/// The review of one page's handwriting, open until it is saved or cancelled.
#[derive(Debug, Clone, PartialEq)]
pub struct Review {
    /// The page the handwriting is on (0-based).
    pub page: usize,
    /// The Markdown text, typed by the person.
    pub text: String,
    /// A note is being written.
    pub busy: bool,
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
}

/// The vault as it is now and the new note's path, or why not.
pub type ReviewMade = Result<Box<(VaultInfo, String)>, String>;

/// Changes to the review.
#[derive(Debug, Clone, PartialEq)]
pub enum ReviewMsg {
    /// Open the review for the shown page's handwriting.
    Open,
    /// The text changed.
    Text(String),
    /// Write the note in the chosen stack.
    Save,
    /// Close the review; nothing is written.
    Cancel,
    /// The note was written, or not.
    Saved(ReviewMade),
}
