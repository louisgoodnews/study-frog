//! The scored reviews: one record per review after an item's first, in time order.

use super::*;

/// One scored review: both predictions and whether the user recalled.
pub(super) struct Record {
    pub(super) at: UnixMs,
    pub(super) recalled: bool,
    pub(super) plain: f32,
    pub(super) state: MemState,
    pub(super) elapsed: f32,
    pub(super) fam: f32,
    pub(super) reviews: u32,
}

/// The scored reviews of every item, sorted by time.
pub(super) fn records(items: &[ReplayItem], params: &Params) -> Vec<Record> {
    let fp = fam_params_default();
    let mut out = Vec::new();
    for item in items {
        let mut events = item.events.clone();
        events.sort_by_key(event_time);
        let mut state: Option<(MemState, UnixMs)> = None;
        let mut ratings = item.ratings.clone();
        ratings.sort_by_key(|(t, _)| *t);
        for (k, (at, rating)) in ratings.iter().enumerate() {
            let next = match &state {
                None => initial_state(*rating, params),
                Some((s, last)) => {
                    let elapsed = ((at.0 - last.0).max(0) / DAY_MS) as f32;
                    let before = events.partition_point(|e| event_time(e) < *at);
                    let fam = familiarity(&events[..before], *at, &item.ctx, &fp)
                        .map_or(0.0, |f| f.value);
                    out.push(Record {
                        at: *at,
                        recalled: *rating != Rating::Again,
                        plain: retrievability(s, elapsed, params),
                        state: *s,
                        elapsed,
                        fam,
                        reviews: k as u32,
                    });
                    next_state(s, *rating, elapsed, params)
                }
            };
            state = Some((next, *at));
        }
    }
    out.sort_by_key(|r| r.at);
    out
}

/// When an event happened.
fn event_time(e: &FamEvent) -> UnixMs {
    match e {
        FamEvent::Rating { at, .. }
        | FamEvent::View { at, .. }
        | FamEvent::Edit { at }
        | FamEvent::Hint { at } => *at,
    }
}
