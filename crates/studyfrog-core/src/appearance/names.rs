//! The words of the appearance settings as written in `app.toml`, and their lookups.

use super::{Accent, Density, StartScreen, ThemeChoice};

/// The value whose word is `name`, if any.
fn pick<T: Copy>(names: &[(T, &str)], name: &str) -> Option<T> {
    names.iter().find(|(_, n)| *n == name).map(|(v, _)| *v)
}

/// The word of a value, or an empty word when the table lacks it.
fn word<T: Copy + PartialEq>(names: &[(T, &'static str)], value: T) -> &'static str {
    names
        .iter()
        .find(|(v, _)| *v == value)
        .map_or("", |(_, n)| n)
}

/// The theme words, as written in `app.toml`.
const THEMES: [(ThemeChoice, &str); 3] = [
    (ThemeChoice::System, "system"),
    (ThemeChoice::Dark, "dark"),
    (ThemeChoice::Light, "light"),
];
/// The density words, as written in `app.toml`.
const DENSITIES: [(Density, &str); 3] = [
    (Density::Compact, "compact"),
    (Density::Comfortable, "comfortable"),
    (Density::Spacious, "spacious"),
];
/// The accent words, as written in `app.toml`.
const ACCENTS: [(Accent, &str); 6] = [
    (Accent::Blue, "blue"),
    (Accent::Green, "green"),
    (Accent::Purple, "purple"),
    (Accent::Orange, "orange"),
    (Accent::Pink, "pink"),
    (Accent::Teal, "teal"),
];
/// The start-screen words, as written in `app.toml`.
const STARTS: [(StartScreen, &str); 3] = [
    (StartScreen::Home, "home"),
    (StartScreen::Library, "library"),
    (StartScreen::Last, "last"),
];

/// Every accent, in the order they are offered.
pub const ACCENT_LIST: [Accent; 6] = [
    Accent::Blue,
    Accent::Green,
    Accent::Purple,
    Accent::Orange,
    Accent::Pink,
    Accent::Teal,
];

/// The word written in `app.toml`.
pub fn theme_name(v: ThemeChoice) -> &'static str {
    word(&THEMES, v)
}
/// The theme for a word.
pub fn theme_from_name(n: &str) -> Option<ThemeChoice> {
    pick(&THEMES, n)
}
/// The word written in `app.toml`.
pub fn density_name(v: Density) -> &'static str {
    word(&DENSITIES, v)
}
/// The density for a word.
pub fn density_from_name(n: &str) -> Option<Density> {
    pick(&DENSITIES, n)
}
/// The word written in `app.toml`.
pub fn accent_name(v: Accent) -> &'static str {
    word(&ACCENTS, v)
}
/// The accent for a word.
pub fn accent_from_name(n: &str) -> Option<Accent> {
    pick(&ACCENTS, n)
}
/// The word written in `app.toml`.
pub fn start_name(v: StartScreen) -> &'static str {
    word(&STARTS, v)
}
/// The start screen for a word.
pub fn start_from_name(n: &str) -> Option<StartScreen> {
    pick(&STARTS, n)
}
