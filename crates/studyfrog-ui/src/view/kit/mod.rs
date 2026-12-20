//! The few building blocks every screen is made of: cards, pills, a primary button, stat tiles,
//! section headings and a progress bar. They take their colours from the theme.

use eframe::egui::{self, Button, Color32, CornerRadius, Frame, Label, Margin, RichText, vec2};
use crate::theme::{palette_of, tint};
pub use super::kit_card::{caption, card, card_button, card_with, group, section};

mod pill;
mod bar_rows;
#[cfg(test)]
mod measured_tests;

pub use pill::*;
pub use bar_rows::*;
