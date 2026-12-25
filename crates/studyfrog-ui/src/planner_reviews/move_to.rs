//! Moves a planned item to another day in the review, and records the change.

use super::{ReviewEffect, items_of, notice};
use crate::effect::Effect;
use crate::model::ui_language::label;
use crate::state::{NoticeKind, State};
use studyfrog_core::civil::date_to_days;
use studyfrog_core::uid::Uid;

/// Moves the planned items of one day to another day in the planner review.
pub(super) fn move_to(state: &mut State, stack: Option<Uid>, from: i64, to: i64) -> Vec<Effect> {
    let items = items_of(&state.planner, stack, from);
    let today = date_to_days(state.planner.today);
    if to < today {
        notice(
            state,
            NoticeKind::Error,
            label(&state.lang, "calendar-reviews-past-day").into_owned(),
        );
        return Vec::new();
    }
    if from == to || items.is_empty() {
        return Vec::new();
    }
    vec![Effect::Reviews(ReviewEffect::Move(stack, items, to))]
}
