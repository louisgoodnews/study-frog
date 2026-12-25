//! Planned reviews: reading the schedule between two days, moving items and undoing a move.
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;

use crate::exec::Worker;
use crate::msg::Msg;
use crate::planner::PlanMsg;

/// Wrap a review message for the app.
fn reviews(m: crate::planner_reviews::ReviewMsg) -> Msg {
    Msg::Plan(PlanMsg::Reviews(m))
}

/// Read the reviews the schedule planned between two local days.
pub fn review_plan(w: &Worker, days: (i64, i64)) -> Msg {
    use crate::planner_reviews::ReviewMsg;
    let result = match &w.session {
        Some(s) => studyfrog_service::review_plan::plan_reviews(s, days).map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    reviews(ReviewMsg::Loaded(result))
}

/// Make the items due on a local day.
pub fn move_reviews(
    w: &Worker,
    (stack, items): (Option<Uid>, &[Uid]),
    day: i64,
    now_ns: i64,
) -> Msg {
    use crate::planner_reviews::ReviewMsg;
    let now = UnixMs(now_ns / 1_000_000);
    let result = match &w.session {
        Some(s) => studyfrog_service::review_plan::move_reviews(s, (stack, items), day, now)
            .map(Box::new)
            .map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    reviews(ReviewMsg::Moved(result))
}

/// Put the due dates of a move back.
pub fn undo_move(w: &Worker, undo: &[studyfrog_service::review_plan::Prior]) -> Msg {
    use crate::planner_reviews::ReviewMsg;
    let result = match &w.session {
        Some(s) => studyfrog_service::review_plan::undo_move(s, undo).map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    reviews(ReviewMsg::Undone(result))
}

/// Perform one effect on the planned reviews.
pub fn reviews_effect(
    w: &Worker,
    effect: crate::planner_reviews::ReviewEffect,
    now_ns: i64,
) -> Msg {
    use crate::planner_reviews::ReviewEffect;
    match effect {
        ReviewEffect::Load(from, to) => review_plan(w, (from, to)),
        ReviewEffect::Move(stack, items, day) => move_reviews(w, (stack, &items), day, now_ns),
        ReviewEffect::Undo(undo) => undo_move(w, &undo),
    }
}
