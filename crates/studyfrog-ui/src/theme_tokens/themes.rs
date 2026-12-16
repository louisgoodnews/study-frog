//! The token sets of the two themes, dark and light, each normal and high contrast, and the tokens of a theme.

use crate::color_science::{Oklch, lch};

use super::{DARK_NEUTRAL_HUE, LIGHT_NEUTRAL_HUE, Tokens};

/// A grey of the dark theme: the dark neutral hue at this lightness and chroma.
const fn dark_grey(l: f32, c: f32) -> Oklch {
    lch(l, c, DARK_NEUTRAL_HUE)
}

/// A grey of the light theme: the light neutral hue at this lightness and chroma.
const fn light_grey(l: f32, c: f32) -> Oklch {
    lch(l, c, LIGHT_NEUTRAL_HUE)
}

/// The tokens of the dark theme with normal contrast.
const DARK: Tokens = Tokens {
    background: dark_grey(0.205, 0.008),
    panel: dark_grey(0.235, 0.008),
    surface: dark_grey(0.265, 0.009),
    surface_hover: dark_grey(0.295, 0.010),
    border: dark_grey(0.47, 0.012),
    text: dark_grey(0.93, 0.004),
    text_weak: dark_grey(0.78, 0.012),
    on_accent: lch(0.14, 0.03, DARK_NEUTRAL_HUE),
    accent_l: 0.77,
    accent_c: 0.13,
};

/// The tokens of the dark theme with high contrast.
const DARK_HIGH: Tokens = Tokens {
    background: dark_grey(0.10, 0.0),
    panel: dark_grey(0.15, 0.004),
    surface: dark_grey(0.20, 0.006),
    surface_hover: dark_grey(0.30, 0.012),
    border: dark_grey(0.74, 0.012),
    text: dark_grey(1.0, 0.0),
    text_weak: dark_grey(0.90, 0.008),
    on_accent: dark_grey(0.0, 0.0),
    accent_l: 0.85,
    accent_c: 0.12,
};

/// The tokens of the light theme with normal contrast.
const LIGHT: Tokens = Tokens {
    background: light_grey(0.950, 0.008),
    panel: light_grey(0.975, 0.006),
    surface: light_grey(1.0, 0.002),
    surface_hover: light_grey(0.925, 0.010),
    border: light_grey(0.86, 0.012),
    text: light_grey(0.24, 0.014),
    text_weak: light_grey(0.52, 0.018),
    on_accent: light_grey(1.0, 0.0),
    accent_l: 0.48,
    accent_c: 0.15,
};

/// The tokens of the light theme with high contrast.
const LIGHT_HIGH: Tokens = Tokens {
    background: light_grey(0.94, 0.006),
    panel: light_grey(0.97, 0.004),
    surface: light_grey(1.0, 0.0),
    surface_hover: light_grey(0.92, 0.010),
    border: light_grey(0.40, 0.014),
    text: light_grey(0.0, 0.0),
    text_weak: light_grey(0.33, 0.014),
    on_accent: light_grey(1.0, 0.0),
    accent_l: 0.42,
    accent_c: 0.16,
};

/// The tokens of a theme.
pub fn tokens(dark: bool, high_contrast: bool) -> Tokens {
    match (dark, high_contrast) {
        (true, false) => DARK,
        (true, true) => DARK_HIGH,
        (false, false) => LIGHT,
        (false, true) => LIGHT_HIGH,
    }
}
