//! Interference: pairs of items that are forgotten close together in time and look alike, share a tag
//! or link to each other (STORY-0104). Pure.

mod counting;
mod judge;
mod pairs;
mod rules;
mod tokens;
mod types;

use counting::common;
pub use counting::{co_lapses, jaccard};
use judge::judge;
pub use pairs::confusion_pairs;
pub use rules::{PairRules, pair_rules_default};
pub use tokens::{tag_set, token_set};
pub use types::{ConfusionPair, PairInput};
