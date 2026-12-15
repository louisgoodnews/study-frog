#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Familiarity: views, notes, the pauses of the fall, edits and stacks.

use studyfrog_core::priority::Priority;
use studyfrog_core::review::Rating::{self, Easy, Good};
use studyfrog_core::time::UnixMs;
use studyfrog_report::familiarity::{
    FamContext, FamEvent, Familiarity, fam_params_default, familiarity, stack_familiarity,
};

#[path = "familiarity_rules/fall.rs"]
mod fall;
#[path = "familiarity_rules/helpers.rs"]
mod helpers;
#[path = "familiarity_rules/notes.rs"]
mod notes;
#[path = "familiarity_rules/stack.rs"]
mod stack;
#[path = "familiarity_rules/views.rs"]
mod views;

use helpers::{day, plain, rating, ten_reviews, value};
