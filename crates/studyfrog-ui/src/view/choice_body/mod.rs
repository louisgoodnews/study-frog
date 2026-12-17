//! Choice questions (EPIC-072): the answer type, which is stored in the front matter as `answer_type`, and the
//! option list, which is read from and written back to the Markdown body. Pure: no egui, no vault access.
//! The body's option markers must agree with the stated answer type; a disagreement is reported, never fixed.

use studyfrog_md::choice::{ChoiceBlock, ChoiceError, parse_choice};
#[cfg(test)]
mod tests;

mod answertype;
mod open_text_needs_confirm;

pub use answertype::*;
pub use open_text_needs_confirm::*;
