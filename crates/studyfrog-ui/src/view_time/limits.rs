/// Seconds without input after which the user counts as away.
pub const IDLE_SECS: f64 = 60.0;
/// The most one tick may add, so a suspended computer does not count as time on the page.
pub const MAX_STEP_SECS: f64 = 5.0;
/// Visits shorter than this are not recorded (accidental opens).
pub const MIN_VIEW_MS: u32 = 1000;
