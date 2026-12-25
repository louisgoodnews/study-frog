//! The zoom of the roadmap: how much of the time axis is shown, and the pixels and ticks each zoom uses.

/// How much of the time axis is shown at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Zoom {
    /// A few weeks, one tick a day.
    Today,
    /// A few months, one tick a week.
    #[default]
    Weeks,
    /// About a year, one tick a month.
    Months,
    /// Several years, one tick a quarter.
    Quarters,
}

/// The zooms in the order of the buttons, with their Fluent label keys.
pub const ZOOMS: [(Zoom, &str); 4] = [
    (Zoom::Today, "ui-items-roadmap-today"),
    (Zoom::Weeks, "ui-items-roadmap-zoom-weeks"),
    (Zoom::Months, "ui-items-roadmap-zoom-months"),
    (Zoom::Quarters, "ui-items-roadmap-zoom-quarters"),
];

/// Pixels per day.
pub fn px_per_day(z: Zoom) -> f32 {
    match z {
        Zoom::Today => 36.0,
        Zoom::Weeks => 10.0,
        Zoom::Months => 3.0,
        Zoom::Quarters => 1.0,
    }
}

/// Days between two ticks of the axis.
pub fn tick_days(z: Zoom) -> i64 {
    match z {
        Zoom::Today => 1,
        Zoom::Weeks => 7,
        Zoom::Months => 30,
        Zoom::Quarters => 91,
    }
}
