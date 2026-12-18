//! Rewriting markdown links and image references when files or folders move or rename.

use crate::folder_ops_path::normalize_segments;
use studyfrog_md::codeblock::{FenceState, advance_fence};

mod find_bracket_paren;
mod split_target_extras;

pub use find_bracket_paren::*;
use split_target_extras::*;
