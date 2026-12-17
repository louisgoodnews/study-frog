#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0114: the four-tier type scale follows the text size, prose keeps 60 to 75 characters per line on average and a line
//! height of 1.5, and the fonts' digits are tabular so ticking numbers do not jitter.

use eframe::egui::{self, FontId, TextStyle};
use std::path::PathBuf;
use studyfrog_core::appearance::{Appearance, TEXT_SIZES};
use studyfrog_ui::typo::{self, TIERS, Tier};

mod views_take_their_text_sizes_from_the_type_scale;
mod with_ui;
#[allow(unused_imports)]
use views_take_their_text_sizes_from_the_type_scale::*;

use with_ui::*;
