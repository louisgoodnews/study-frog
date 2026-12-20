//! The type of an item as the rehearsal screen shows it: title, prompt, answer and what is attached.

use studyfrog_core::review::Rating;

/// An item reduced to what is asked and what is answered, trimmed for display.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ItemContent {
    /// The item's title.
    pub title: String,
    /// What is shown first: a card's front, a question's prompt, a note's title.
    pub prompt: String,
    /// What is revealed: a card's back, a question's reference answer, a note's body.
    pub answer: String,
    /// The rating of the item's latest review before now; `None` for an item never reviewed.
    pub previous: Option<Rating>,
    /// Where the item was made from (such as `bio/cells.pdf#page=3`), if it says.
    pub source: Option<String>,
    /// The item's colour (a palette word or `#RRGGBB`), if it has one.
    pub color: Option<String>,
    /// What a typed answer is compared with when it is not the whole answer (a cloze gap's words).
    pub expected: Option<String>,
    /// The picture and masks of an image occlusion card.
    pub occlusion: Option<Box<crate::content_occlusion::OcclusionView>>,
    /// True when the item is a note, stack or diary entry (never forced into typed text answers).
    pub is_note: bool,
    /// Timestamped comments attached to the item (STORY-0135, STORY-0140).
    pub comments: Vec<studyfrog_core::comment::ItemComment>,
    /// The case study the question is, with its options, decision and rubric (STORY-0199).
    pub case: Option<Box<studyfrog_rehearsal::case_study::CaseStudyItem>>,
    /// The front-matter `answer_type` (`open`, `single` or `multiple`) of a choice item, if it has one.
    pub answer_type: Option<String>,
    /// The front-matter `language` (such as `en` or `de`), if it has one. Read aloud is English only (DEC-0045).
    pub language: Option<String>,
    /// The item's own format when it is a card or a question (STORY-0329); `None` for a note, stack or diary entry.
    pub fit: Option<studyfrog_core::format_fit::FitFormat>,
    /// The item's hint, Markdown; empty when it has none (STORY-0326).
    pub hint: String,
}
