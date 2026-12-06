//! How the application looks and starts: theme, size, density, colours, motion, the start screen and the window.
//! Plain data kept per user in `app.toml`; the names are the words written there.

mod defaults;
mod names;

pub use defaults::appearance_default;
pub use names::{
    ACCENT_LIST, accent_from_name, accent_name, density_from_name, density_name, start_from_name,
    start_name, theme_from_name, theme_name,
};

/// Which theme to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    /// The system's, followed while the application runs.
    #[default]
    System,
    /// Dark.
    Dark,
    /// Light.
    Light,
}

/// How much room controls and lists take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Density {
    /// Tight.
    Compact,
    /// The default.
    #[default]
    Comfortable,
    /// Roomy.
    Spacious,
}

/// The colour of selections, links and the main button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Accent {
    /// Blue.
    Blue,
    /// Green.
    Green,
    /// Purple, violet (the default, STORY-0226 and EPIC-073).
    #[default]
    Purple,
    /// Orange.
    Orange,
    /// Pink.
    Pink,
    /// Teal.
    Teal,
}

/// Which screen opens when a vault opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StartScreen {
    /// Home.
    #[default]
    Home,
    /// The library.
    Library,
    /// The screen that was open last.
    Last,
}

/// Where the window was: size, place (not every system tells it) and whether it was maximised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowState {
    /// Inner width in points.
    pub width: u32,
    /// Inner height in points.
    pub height: u32,
    /// Left edge on the desktop, when known.
    pub x: Option<i32>,
    /// Top edge on the desktop, when known.
    pub y: Option<i32>,
    /// Maximised.
    pub maximized: bool,
}

/// Every appearance and start-up setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Appearance {
    /// Dark, light or the system's.
    pub theme: ThemeChoice,
    /// Interface size in percent.
    pub zoom: u16,
    /// Text size in percent, on top of the interface size.
    pub text: u16,
    /// Room around things.
    pub density: Density,
    /// The accent colour.
    pub accent: Accent,
    /// Text and borders at a higher contrast.
    pub high_contrast: bool,
    /// No animations.
    pub reduced_motion: bool,
    /// The screen to open first.
    pub start: StartScreen,
    /// The screen open last (a stable word such as `calendar`), used by [`StartScreen::Last`].
    pub last_screen: Option<String>,
    /// The sidebar starts folded away.
    pub sidebar_folded: bool,
    /// Zen mode (no sidebar, no status bar) comes on by itself during a rehearsal or exam run.
    pub zen_in_runs: bool,
    /// Remember the window's size and place.
    pub remember_window: bool,
    /// The remembered window.
    pub window: Option<WindowState>,
}

/// Interface sizes offered, in percent.
pub const ZOOMS: [u16; 9] = [70, 80, 90, 100, 110, 125, 150, 175, 200];
/// Text sizes offered, in percent.
pub const TEXT_SIZES: [u16; 6] = [85, 90, 100, 110, 125, 150];
/// What the config file accepts for the sizes, in percent.
pub const ZOOM_RANGE: std::ops::RangeInclusive<u16> = 50..=300;
/// What the config file accepts for the text size, in percent.
pub const TEXT_RANGE: std::ops::RangeInclusive<u16> = 70..=200;

/// The step before (`-1`) or after (`1`) `current` in `steps`; stays at the ends and snaps to the nearest step
/// when `current` is not one of them.
pub fn step_of(steps: &[u16], current: u16, by: i8) -> u16 {
    let nearest = steps
        .iter()
        .enumerate()
        .min_by_key(|(_, s)| s.abs_diff(current))
        .map_or(0, |(i, _)| i);
    let at = nearest
        .saturating_add_signed(isize::from(by))
        .min(steps.len() - 1);
    steps[at]
}
