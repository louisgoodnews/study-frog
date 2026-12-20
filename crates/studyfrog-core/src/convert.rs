//! Converting a card into a question and back (STORY-0329). The item keeps its identity (`Meta`) and its stack; the
//! card's back becomes the question's reference answer, and a question's reference becomes the card's back. A card
//! has no place for a question's `accepted`, `rubric` and `min_score`, so those are returned as [`QuestionFields`]
//! and handed back on the way to a question: the round trip loses nothing. Pure.

use crate::items::{Card, DEFAULT_MIN_SCORE, Question};

/// The question-only fields of a question that a card does not hold. Kept by the caller while the item is a card.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestionFields {
    /// Alternative reference answers (`accepted`).
    pub accepted: Vec<String>,
    /// Required key points (`rubric`).
    pub rubric: Vec<String>,
    /// The minimum score to pass (`min_score`).
    pub min_score: f32,
}

/// The fields of a question that has none of them set: no alternatives, no rubric, the default minimum score.
pub fn blank_fields() -> QuestionFields {
    QuestionFields {
        accepted: Vec::new(),
        rubric: Vec::new(),
        min_score: DEFAULT_MIN_SCORE,
    }
}

/// Turn a card into a question. The answer text is kept as the reference answer; the question's own fields come from
/// `fields` (see [`blank_fields`] for a card that never was a question).
pub fn card_to_question(card: Card, fields: QuestionFields) -> Question {
    Question {
        meta: card.meta,
        stack: card.stack,
        prompt: card.front,
        reference: card.back,
        accepted: fields.accepted,
        rubric: fields.rubric,
        min_score: fields.min_score,
        hint: card.hint,
    }
}

/// Turn a question into a card. The reference answer is kept as the back. The question's `accepted`, `rubric` and
/// `min_score` are returned beside the card so that [`card_to_question`] can restore them.
pub fn question_to_card(question: Question) -> (Card, QuestionFields) {
    let fields = QuestionFields {
        accepted: question.accepted,
        rubric: question.rubric,
        min_score: question.min_score,
    };
    let card = Card {
        meta: question.meta,
        stack: question.stack,
        reversible: false,
        front: question.prompt,
        back: question.reference,
        hint: question.hint,
    };
    (card, fields)
}
