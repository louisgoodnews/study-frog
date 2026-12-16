//! The palette of a theme from its tokens: each colour as sRGB, the accent and status hues at one lightness.

use studyfrog_core::appearance::Accent;

use crate::color_science::{Oklch, lch, oklch_to_rgb};
use crate::theme::Palette;

use super::themes::tokens;
use super::{ALT_HUE, DANGER_HUE, GRADIENT_DARK_LIFT, SUCCESS_HUE, Tokens, WARNING_HUE};

/// The OKLCH hue of an accent.
pub fn accent_hue(accent: Accent) -> f32 {
    match accent {
        Accent::Blue => 258.0,
        Accent::Green => 150.0,
        Accent::Purple => 295.0,
        Accent::Orange => 55.0,
        Accent::Pink => 355.0,
        Accent::Teal => 195.0,
    }
}

/// A colour at the theme's accent lightness and chroma in `hue` (chroma lowered to fit sRGB).
pub fn chromatic(t: &Tokens, hue: f32) -> Oklch {
    lch(t.accent_l, t.accent_c, hue)
}

/// The palette of a theme, contrast and accent, computed from the tokens.
pub fn build(dark: bool, high_contrast: bool, accent: Accent) -> Palette {
    let t = tokens(dark, high_contrast);
    let at = |hue| oklch_to_rgb(chromatic(&t, hue));
    // High-contrast dark: the gradient ends are lighter than the accent, so black text reaches the APCA target.
    let gradient_l = if dark && high_contrast {
        t.accent_l + GRADIENT_DARK_LIFT
    } else {
        t.accent_l
    };
    let at_lightness = |hue, l| oklch_to_rgb(lch(l, t.accent_c, hue));
    Palette {
        background: oklch_to_rgb(t.background),
        panel: oklch_to_rgb(t.panel),
        surface: oklch_to_rgb(t.surface),
        surface_hover: oklch_to_rgb(t.surface_hover),
        border: oklch_to_rgb(t.border),
        text: oklch_to_rgb(t.text),
        text_weak: oklch_to_rgb(t.text_weak),
        accent: at(accent_hue(accent)),
        on_accent: oklch_to_rgb(t.on_accent),
        success: at(SUCCESS_HUE),
        warning: at(WARNING_HUE),
        danger: at(DANGER_HUE),
        alt: at(ALT_HUE),
        gradient_start: at_lightness(accent_hue(accent), gradient_l),
        gradient_stop: at_lightness(ALT_HUE, gradient_l),
    }
}
