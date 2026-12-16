//! One look for the whole app: colours, spacing and type sizes, for the dark and the light theme.
//! The palette is OKLCH data (`theme_tokens`); [`apply`] turns it into egui's style once at start-up, and views read the
//! colours they need through [`palette`].

/// The redesign's visual tokens (STORY-0213): cards, rail, ring, gradient card, avatars and badges.
pub mod style;

mod colour;
mod egui_style;
mod lookup;
mod metrics;

use eframe::egui::Color32;
use studyfrog_core::appearance::Accent;

pub use colour::{blend, tint};
pub(crate) use egui_style::visuals;
pub use lookup::{look_of, palette, palette_of, palette_with};
pub(crate) use lookup::set_look;
pub use metrics::{GAP_ITEM, GAP_SECTION, GAP_TIGHT, MIN_TARGET, PAD_CARD};

/// The colours of one theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// The window background.
    pub background: Color32,
    /// Panels (top bar, sidebar, status bar).
    pub panel: Color32,
    /// Cards and popups.
    pub surface: Color32,
    /// A surface under the pointer.
    pub surface_hover: Color32,
    /// Outlines.
    pub border: Color32,
    /// Normal text.
    pub text: Color32,
    /// Secondary text.
    pub text_weak: Color32,
    /// The main colour: primary buttons, selection, progress.
    pub accent: Color32,
    /// Text on an accent fill.
    pub on_accent: Color32,
    /// Good / done / correct.
    pub success: Color32,
    /// Careful / due soon.
    pub warning: Color32,
    /// Wrong / overdue / error.
    pub danger: Color32,
    /// A fourth colour that is not the accent, for kinds that need one (appointments, notes in the graph).
    pub alt: Color32,
    /// The headline gradient's start: the accent, a little lighter in high-contrast dark mode so black text passes.
    pub gradient_start: Color32,
    /// The headline gradient's end: the alt colour, lightened the same way as `gradient_start`.
    pub gradient_stop: Color32,
}

/// What of the user's appearance settings the palette depends on; kept in egui's memory by [`crate::theme_apply`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Look {
    /// The accent colour.
    pub accent: Accent,
    /// Text and borders at a higher contrast.
    pub high_contrast: bool,
}
