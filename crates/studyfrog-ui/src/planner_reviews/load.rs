//! Loading the planned reviews: whether they are shown, the read for the visible grid and the items of a day.

use studyfrog_core::civil::date_to_days;
use studyfrog_core::uid::Uid;

use crate::effect::Effect;
use crate::planner::{Planner, grid_of};
use crate::state::State;
use super::types::ReviewEffect;

/// Whether the calendar shows the planned reviews.
pub fn shown(state: &State) -> bool {
    !state.app.calendar_reviews_off
}

/// The effect that reads the reviews planned for the visible grid (nothing for a month wholly in the past).
pub fn reload(state: &State) -> Vec<Effect> {
    let p = &state.planner;
    let grid = grid_of(p.month);
    let (from, to) = (
        date_to_days(p.today).max(date_to_days(grid[0])),
        date_to_days(grid[41]),
    );
    if shown(state) && p.loaded && from <= to {
        vec![Effect::Reviews(ReviewEffect::Load(from, to))]
    } else {
        Vec::new()
    }
}

/// The items of the entry on `day` for `stack`.
pub(super) fn items_of(p: &Planner, stack: Option<Uid>, day: i64) -> Vec<Uid> {
    p.reviews
        .iter()
        .find(|e| e.stack == stack && e.day == day)
        .map(|e| e.items.clone())
        .unwrap_or_default()
}
