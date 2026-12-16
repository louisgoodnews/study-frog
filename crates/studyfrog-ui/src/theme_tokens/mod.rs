//! The palettes as perceptual design tokens (STORY-0113, `docs/specs/ui-colour-and-type.md`). Every colour is
//! written in OKLCH: surfaces climb in equal lightness steps, and in each theme all six accents and the status
//! colours share one lightness and one chroma (as much chroma as sRGB allows at that lightness), so switching the
//! accent or reading a row of coloured badges never makes one colour look brighter than the others. The APCA
//! contrast of every pair the theme uses is tested (`tests/appearance_apca.rs`).

mod build;
mod themes;

pub use build::{accent_hue, build, chromatic};
pub use themes::tokens;

use crate::color_science::Oklch;

/// The hue of the light theme's greys: lavender (STORY-0226).
pub const LIGHT_NEUTRAL_HUE: f32 = 295.0;
/// The hue of the dark theme's greys: deep blue-grey (STORY-0226).
pub const DARK_NEUTRAL_HUE: f32 = 250.0;
/// The hue of `success`.
pub const SUCCESS_HUE: f32 = 150.0;
/// The hue of `warning`.
pub const WARNING_HUE: f32 = 75.0;
/// The hue of `danger`.
pub const DANGER_HUE: f32 = 27.0;
/// The hue of `alt` (the colour that is not the accent).
pub const ALT_HUE: f32 = 325.0;

/// The lightness, chroma and greys of one theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    /// Wells: text fields, code, the darkest (dark) or most sunken (light) step.
    pub background: Oklch,
    /// Panels and the page.
    pub panel: Oklch,
    /// Cards and popups, one step above the panel.
    pub surface: Oklch,
    /// A surface under the pointer, and quiet button fills.
    pub surface_hover: Oklch,
    /// Hairlines.
    pub border: Oklch,
    /// Body text.
    pub text: Oklch,
    /// Secondary text.
    pub text_weak: Oklch,
    /// Text on an accent fill.
    pub on_accent: Oklch,
    /// The one lightness of the accents and status colours.
    pub accent_l: f32,
    /// Their chroma (less where sRGB cannot show it at that lightness and hue).
    pub accent_c: f32,
}

/// How much lighter the headline gradient's ends are in high-contrast dark mode (lightness points, OKLCH).
pub const GRADIENT_DARK_LIFT: f32 = 0.01;
