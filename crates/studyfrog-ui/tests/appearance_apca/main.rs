#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0113: every text/background pair the theme uses meets its APCA target (the table in
//! `docs/specs/ui-colour-and-type.md`) in all 2 x 2 x 6 themes, contrasts and accents; accents and status colours
//! share one OKLCH lightness and chroma; surfaces climb in equal lightness steps.

use eframe::egui::Color32;
use studyfrog_core::appearance::{ACCENT_LIST, Accent};
use studyfrog_core::item_color::PALETTE;
use studyfrog_md::hue::HUES;
use studyfrog_ui::color_science::{apca_abs, max_chroma, rgb_to_oklch};
use studyfrog_ui::item_look::card_colors;
use studyfrog_ui::theme::{Look, Palette, palette_with};
use studyfrog_ui::theme_hue::hue_color;
use studyfrog_ui::theme_tokens::{
    ALT_HUE, DANGER_HUE, SUCCESS_HUE, WARNING_HUE, accent_hue, tokens,
};

mod accents_and_status_colours_share_one_lightness_and_chroma;
mod text;
#[allow(unused_imports)]
use accents_and_status_colours_share_one_lightness_and_chroma::*;

use text::*;
