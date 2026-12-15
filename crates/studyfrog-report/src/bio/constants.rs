//! Time units and the windows after a drink or a meal in which reviews count as hydrated or fed.

/// Milliseconds in an hour.
const HOUR_MS: i64 = 3_600_000;
/// Milliseconds in a day.
pub(super) const DAY_MS: i64 = 86_400_000;
/// How long after a drink its reviews count as hydrated: three hours.
pub(super) const HYDRATION_WINDOW_MS: i64 = 3 * HOUR_MS;
/// How long after a meal its reviews count as fed: five hours.
pub(super) const MEAL_WINDOW_MS: i64 = 5 * HOUR_MS;
