//! The default appearance: the system theme, 100 percent, comfortable, blue and Home.

use super::{Accent, Appearance, Density, StartScreen, ThemeChoice};

/// The defaults: the system's theme, 100 percent, comfortable, blue, Home.
pub fn appearance_default() -> Appearance {
    Appearance {
        theme: ThemeChoice::default(),
        zoom: 100,
        text: 100,
        density: Density::default(),
        accent: Accent::default(),
        high_contrast: false,
        reduced_motion: false,
        start: StartScreen::default(),
        last_screen: None,
        sidebar_folded: false,
        zen_in_runs: false,
        remember_window: true,
        window: None,
    }
}

impl Default for Appearance {
    fn default() -> Self {
        appearance_default()
    }
}
