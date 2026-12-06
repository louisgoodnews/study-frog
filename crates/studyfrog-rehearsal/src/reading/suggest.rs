//! Suggested ratings from reading time and from the user's own difficulty mark.

use studyfrog_core::event::Difficulty;
use studyfrog_core::review::Rating;

use super::pace::{ReadingParams, expected_ms};

/// Why a rating is suggested.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// A known item was read quickly and recalled: it looks easy.
    KnownAndFast,
    /// A new item was read quickly and still rated well: it was probably not read.
    NewAndFast,
    /// Reading took much longer than the words should need: a sign of struggle.
    Slow,
    /// The user marked the item difficult although the rating was good.
    MarkedDifficult,
    /// The user marked the item easy and rated it Good.
    MarkedEasy,
}

/// A suggested rating.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Suggestion {
    /// The rating to consider instead of the one given.
    pub rating: Rating,
    /// Why.
    pub reason: Reason,
}

/// The suggestion for one item, if its reading time says something its rating does not.
///
/// A fast read of a known item rated Good becomes Easy; a fast read of a new item rated Good or Easy
/// becomes Hard (it went by too fast to have been read). A slow read lowers a Good to Hard and an
/// Easy to Good: the struggle shows even if the answer came in the end. A low rating is never softened.
pub fn suggest(
    words: usize,
    read_ms: u32,
    previous: Option<Rating>,
    rated: Rating,
    p: &ReadingParams,
) -> Option<Suggestion> {
    if words < p.min_words {
        return None;
    }
    // read_ms against expected_ms * percent / 100, in whole numbers.
    let (actual, expected) = (u64::from(read_ms) * 100, u64::from(expected_ms(words, p)));
    let by = |rating, reason| Some(Suggestion { rating, reason });
    if actual < expected * u64::from(p.fast_percent) {
        return match (previous, rated) {
            (Some(_), Rating::Good) => by(Rating::Easy, Reason::KnownAndFast),
            (None, Rating::Good | Rating::Easy) => by(Rating::Hard, Reason::NewAndFast),
            _ => None,
        };
    }
    if actual > expected * u64::from(p.slow_percent) {
        return match rated {
            Rating::Easy => by(Rating::Good, Reason::Slow),
            Rating::Good => by(Rating::Hard, Reason::Slow),
            _ => None,
        };
    }
    None
}

/// The suggestion from the user's own mark: an item marked difficult but rated Good or Easy is
/// suggested Hard; an item marked easy and rated Good is suggested Easy. A medium mark, an unmarked
/// item and a low rating suggest nothing.
pub fn suggest_from_mark(marked: Option<Difficulty>, rated: Rating) -> Option<Suggestion> {
    match (marked, rated) {
        (Some(Difficulty::Difficult), Rating::Good | Rating::Easy) => Some(Suggestion {
            rating: Rating::Hard,
            reason: Reason::MarkedDifficult,
        }),
        (Some(Difficulty::Easy), Rating::Good) => Some(Suggestion {
            rating: Rating::Easy,
            reason: Reason::MarkedEasy,
        }),
        _ => None,
    }
}
