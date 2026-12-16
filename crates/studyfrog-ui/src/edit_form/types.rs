//! The editor's form types: the text areas, the form itself, and the changes the editor can make.

use crate::view::choice_body::AnswerType;
use studyfrog_core::event::Difficulty;
use studyfrog_core::priority::Priority;
use studyfrog_core::status::Status;

/// One multi-line text area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditField {
    /// Label shown above the area (also its accessible name).
    pub label: &'static str,
    /// The text.
    pub text: String,
    /// Visible rows.
    pub rows: usize,
}

/// Title, tags and the kind-specific text areas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditForm {
    /// Title.
    pub title: String,
    /// Tags, comma separated.
    pub tags: String,
    /// Text areas in display order.
    pub fields: Vec<EditField>,
    /// The priority the item states itself; `None`: inherit.
    pub priority: Option<Priority>,
    /// The difficulty the item states itself; `None`: inherit.
    pub difficulty: Option<Difficulty>,
    /// The status the item states itself; `None`: derived from its history.
    pub status: Option<Status>,
    /// The answer type of a question, stored as `answer_type` in the front matter (EPIC-072).
    pub answer_type: AnswerType,
    /// The subjects a stack names (empty for other kinds and for a stack that names none).
    pub subjects: Vec<String>,
    /// The other stacks that reference this item (by stack UID string).
    pub referenced_by: Vec<String>,
    /// The item's colour (a palette word or `#RRGGBB`); `None`: no colour.
    pub color: Option<String>,
    /// The image occlusion masks of a card (STORY-0109); `None`: not an occlusion card.
    pub occlusion: Option<studyfrog_md::occlusion::Occlusion>,
    /// Timestamped comments on the item (STORY-0135).
    pub comments: Vec<studyfrog_core::comment::ItemComment>,
}

/// A change in the editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditAction {
    /// The title field.
    Title(String),
    /// The tags field.
    Tags(String),
    /// A text area, by index.
    Field(usize, String),
    /// The item's own priority; `None` takes the stack's.
    Priority(Option<Priority>),
    /// The item's own difficulty; `None` takes the stack's.
    Difficulty(Option<Difficulty>),
    /// The answer type of a question (EPIC-072).
    AnswerType(AnswerType),
    /// The item's own status; `None` leaves it to the history.
    Status(Option<Status>),
    /// The item's colour (a palette word or `#RRGGBB`); `None` removes it.
    Color(Option<String>),
    /// A subject of a stack on or off.
    Subject(String, bool),
    /// Add a reference to this stack (by stack UID string).
    AddReference(String),
    /// Remove a reference to this stack (by stack UID string).
    RemoveReference(String),
    /// Show or hide the confirmation prompt before deleting the open item.
    AskDelete(bool),
    /// Confirm deleting the open item.
    ConfirmDelete,
    /// The card's image occlusion masks; `None` makes it an ordinary card again.
    Occlusion(Option<studyfrog_md::occlusion::Occlusion>),
    /// Add a comment to the item.
    AddComment(studyfrog_core::comment::ItemComment),
    /// Delete a comment by its id.
    DeleteComment(String),
}
