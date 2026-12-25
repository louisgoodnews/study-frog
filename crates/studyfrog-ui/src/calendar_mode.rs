//! Calendar view mode definitions (STORY-0141, STORY-0142).

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use crate::view::help::tr;

/// Which scale or view the calendar is currently displaying.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalendarViewMode {
    /// Full 6-week month grid with side agenda.
    #[default]
    Month,
    /// 7-day hourly column grid (06:00 to 22:00).
    Week,
    /// Detailed single-day agenda with hour slots and review workload.
    Day,
    /// Weekly recurring academic timetable for lectures and lessons.
    Timetable,
}

/// Available calendar modes in toolbar display order.
pub const CALENDAR_VIEW_MODES: [CalendarViewMode; 4] = [
    CalendarViewMode::Month,
    CalendarViewMode::Week,
    CalendarViewMode::Day,
    CalendarViewMode::Timetable,
];

/// Interns a dynamically translated label into a bounded static cache (capped at 256 entries).
fn intern_static(text: String) -> &'static str {
    static CACHE: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let lock = CACHE.get_or_init(|| Mutex::new(HashSet::new()));
    let mut set = lock.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&existing) = set.get(text.as_str()) {
        return existing;
    }
    if set.len() < 256 {
        let leaked: &'static str = Box::leak(text.into_boxed_str());
        set.insert(leaked);
        return leaked;
    }
    ""
}

/// Human-readable label for the mode button.
pub fn calendar_view_mode_name(mode: CalendarViewMode) -> &'static str {
    let key = match mode {
        CalendarViewMode::Month => "calendar-mode-month",
        CalendarViewMode::Week => "calendar-mode-week",
        CalendarViewMode::Day => "calendar-mode-day",
        CalendarViewMode::Timetable => "calendar-timetable-panel-title",
    };
    intern_static(tr(key))
}
