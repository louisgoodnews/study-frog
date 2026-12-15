//! Summary of the bio events in the last 24 hours, and of the most recent of each kind.

use super::*;

/// Compute [`BioSummary`] from `events` relative to `now_ms`.
pub fn summarize_bio(events: &[BioEvent], now_ms: i64) -> BioSummary {
    let cutoff_24h = now_ms - DAY_MS;
    let mut s = BioSummary {
        total_events: events.len(),
        ..BioSummary::default()
    };

    for ev in events {
        let t = ev.at_ms.0;
        let recent = t >= cutoff_24h && t <= now_ms;
        match ev.kind {
            BioKind::Eat => {
                if s.last_eat_ms.is_none_or(|prev| t > prev) {
                    s.last_eat_ms = Some(t);
                }
                if recent {
                    s.eat_count_24h += 1;
                }
            }
            BioKind::Drink => {
                if s.last_drink_ms.is_none_or(|prev| t > prev) {
                    s.last_drink_ms = Some(t);
                }
                if recent {
                    s.drink_count_24h += 1;
                }
            }
            BioKind::Sleep => {
                let dur_min = ev.end_ms.map(|end| ((end.0 - t).max(0) / 60_000) as u32);
                if s.last_sleep_ms.is_none_or(|prev| t > prev) {
                    s.last_sleep_ms = Some(t);
                    s.last_sleep_minutes = dur_min;
                }
                if recent {
                    s.sleep_minutes_24h = s.sleep_minutes_24h.saturating_add(dur_min.unwrap_or(0));
                }
            }
        }
    }
    s
}
