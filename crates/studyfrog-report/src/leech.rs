//! Leeches: items that keep failing or eat time, found by several signals at once (STORY-0104). Pure.

use std::collections::HashMap;

use studyfrog_core::review::Rating;

mod counts;
mod find;
mod judge;
mod medians;
mod rules;
mod types;

use counts::{lapses, streak};
pub use find::find_leeches;
use judge::judge;
use medians::group_medians;
pub use rules::{LeechRules, leech_rules_default};
pub use types::{LeechInput, LeechItem, LeechReason};
