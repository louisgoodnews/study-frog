//! Diary screen data types and state. Pure data and free functions.
//! See `docs/specs/diary.md`.

use std::collections::BTreeMap;
use studyfrog_core::civil::Date;
use studyfrog_core::diary::{RatingValue, STANDARD_SCALES};
use studyfrog_core::uid::Uid;
use studyfrog_store::diary::StoredDiaryEntry;

mod diaryviewmode;
mod diary_state_default;

pub use diaryviewmode::*;
pub use diary_state_default::*;
