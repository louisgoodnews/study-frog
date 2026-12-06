//! What the time spent on an item says about it. Pure.
//!
//! People read at a fairly steady pace, so the time between revealing the back of an item and
//! rating it, compared with the time its words should take, hints at how familiar the text is:
//! reading far faster than the baseline means the text was already known (easy) or was not read
//! at all because it means nothing to the reader yet (hard).

mod pace;
mod record;
mod suggest;

pub use pace::{
    DEFAULT_WPM, ReadingParams, expected_ms, measured_wpm, reading_params, reading_params_default,
    word_count,
};
pub use record::{ItemRecord, item_records};
pub use suggest::{Reason, Suggestion, suggest, suggest_from_mark};
