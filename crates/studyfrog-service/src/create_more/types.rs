//! The types of item creation: what can be created, the input, and what was created.

/// What can be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewKind {
    /// A stack (a folder with a `_stack.md`).
    Stack,
    /// A note.
    Note,
    /// A flashcard.
    Card,
    /// A question with a reference answer.
    Question,
}

/// The input of [`create_item`].
#[derive(Debug, Clone, Copy)]
pub struct NewItem<'a> {
    /// What to create.
    pub kind: NewKind,
    /// Title; empty means "derive it from the text" for cards and questions.
    pub title: &'a str,
    /// The main text: a stack's description, a note's body, a card's front, a question's prompt.
    pub text: &'a str,
    /// The second text: a card's back or a question's reference answer.
    pub answer: &'a str,
    /// Tags.
    pub tags: &'a [String],
    /// The stack (vault-relative folder) it goes into. Required for everything but a stack, where
    /// `None` means a top-level stack.
    pub parent: Option<&'a str>,
    /// Where the text came from, such as `docs/book.pdf#page=3` (written as the `source` key).
    pub source: Option<&'a str>,
    /// The priority the user chose; `None` leaves the default (medium; a stack states none).
    pub priority: Option<studyfrog_core::priority::Priority>,
    /// The difficulty the user chose; `None` leaves the default (difficult; a stack states none).
    pub difficulty: Option<studyfrog_core::event::Difficulty>,
    /// Another stack that references this item (optional).
    pub also_in: Option<&'a str>,
    /// For a question: `open`, `single` or `multiple`, written as the `answer_type` key; `None` writes none.
    pub answer_type: Option<&'a str>,
    /// The optional hint of a card or question, Markdown; empty writes none (STORY-0326).
    pub hint: &'a str,
}

/// What was created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Created {
    /// The title it got.
    pub title: String,
    /// Its vault-relative path.
    pub path: String,
    /// Its id, when known (so a notice can open it).
    pub uid: Option<studyfrog_core::uid::Uid>,
}
