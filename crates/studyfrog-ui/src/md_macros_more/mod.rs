//! Extended macro expansions and macro table (STORY-0143).

use studyfrog_md::hue::{hue_from_name, hue_hex};
use crate::md_macros::{Expansion, text};

mod size;
mod bold;

pub use size::*;
pub use bold::*;
