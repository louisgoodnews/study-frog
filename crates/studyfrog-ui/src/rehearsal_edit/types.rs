//! The rehearsal edit's types: the open item's editor state, its messages and its effects.

use studyfrog_core::uid::Uid;
use studyfrog_md::doc::Doc;
use studyfrog_service::create_more::NewKind;
use studyfrog_service::document::LoadedDoc;

/// Data of the rehearsal edit modal dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct EditCardModal {
    /// Item identifier.
    pub uid: Uid,
    /// Absolute or vault-relative path to source file.
    pub path: String,
    /// Content hash when loaded to detect external changes.
    pub hash: u64,
    /// Original loaded document.
    pub doc: Doc,
    /// Item kind (card, question, note).
    pub kind: NewKind,
    /// Item title.
    pub title: String,
    /// Front / prompt / body markdown text.
    pub text: String,
    /// Back / reference answer markdown text.
    pub answer: String,
    /// Comma-separated tag list.
    pub tags: String,
    /// Whether an asynchronous save operation is in flight.
    pub busy: bool,
    /// Error message from load or save, if any.
    pub error: Option<String>,
}

/// Messages of the in-rehearsal editor.
#[derive(Debug, Clone, PartialEq)]
pub enum RehearsalEditMsg {
    /// Request opening modal for the item.
    Open(Uid),
    /// Loaded document from disk.
    Loaded(Uid, Box<Result<LoadedDoc, String>>),
    /// Title changed.
    EditTitle(String),
    /// Front/prompt body changed.
    EditText(String),
    /// Back/answer body changed.
    EditAnswer(String),
    /// Tags string changed.
    EditTags(String),
    /// Trigger save operation.
    Save,
    /// Save completed.
    Saved(Result<Uid, String>),
    /// Close the modal without saving.
    Close,
    /// Toggle comments drawer during rehearsal (STORY-0140).
    ToggleComments,
    /// Draft comment text changed.
    DraftComment(String),
    /// Submit comment for an item.
    SubmitComment(Uid),
}

/// Side effects performed for in-rehearsal editing.
#[derive(Debug, Clone, PartialEq)]
pub enum RehearsalEditEffect {
    /// Read a document for editing.
    Load(Uid),
    /// Save edited document: (uid, path, doc, hash).
    Save(Uid, String, Box<Doc>, u64),
    /// Append a comment to an item on disk: (uid, comment).
    AppendComment(Uid, studyfrog_core::comment::ItemComment),
}
