//! Converting a card into a question and back (STORY-0329). The item keeps its identity (`Meta`) and its stack; the
//! card's back becomes the question's reference answer, and a question's reference becomes the card's back. Pure.

use crate::items::{Card, DEFAULT_MIN_SCORE, Question};

/// Turn a card into a question. The answer text is kept as the reference answer; the question's alternative answers
/// and rubric start empty and its minimum score takes the default.
pub fn card_to_question(card: Card) -> Question {
    Question {
        meta: card.meta,
        stack: card.stack,
        prompt: card.front,
        reference: card.back,
        accepted: Vec::new(),
        rubric: Vec::new(),
        min_score: DEFAULT_MIN_SCORE,
    }
}

/// Turn a question into a card. The reference answer is kept as the back. A card has no place for the question's
/// `accepted` answers, `rubric` or `min_score`, so they are not carried over (see the story's notes).
pub fn question_to_card(question: Question) -> Card {
    Card {
        meta: question.meta,
        stack: question.stack,
        reversible: false,
        front: question.prompt,
        back: question.reference,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idx::idx;
    use crate::meta::Meta;
    use crate::stack::Stack;
    use crate::uid::Uid;

    fn card() -> Card {
        Card {
            meta: Meta {
                uid: Uid(7),
                title: "Capital".into(),
                tags: vec!["geo".into()],
                aliases: Vec::new(),
                created: None,
                updated: None,
            },
            stack: idx::<Stack>(0),
            reversible: true,
            front: "Capital of France?".into(),
            back: "Paris".into(),
        }
    }

    #[test]
    fn card_becomes_question_keeping_the_answer_as_reference() {
        let q = card_to_question(card());
        assert_eq!(q.prompt, "Capital of France?");
        assert_eq!(q.reference, "Paris");
        assert_eq!(q.meta.uid, Uid(7));
        assert_eq!(q.meta.tags, ["geo"]);
        assert_eq!(q.stack, idx::<Stack>(0));
        assert!(q.accepted.is_empty() && q.rubric.is_empty());
        assert_eq!(q.min_score, DEFAULT_MIN_SCORE);
    }

    #[test]
    fn card_question_card_round_trip_keeps_the_prompt_and_answer() {
        let back = question_to_card(card_to_question(card()));
        assert_eq!(back.front, "Capital of France?");
        assert_eq!(back.back, "Paris");
        assert_eq!(back.meta.uid, Uid(7));
        assert!(!back.reversible);
    }

    #[test]
    fn question_to_card_keeps_the_reference_as_the_back() {
        let mut q = card_to_question(card());
        q.reference = "Paris, France".into();
        let c = question_to_card(q);
        assert_eq!(c.back, "Paris, France");
    }
}
