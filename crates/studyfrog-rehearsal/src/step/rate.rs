//! Rating the current item: the rating event, and where the item goes next in the queue.

use studyfrog_core::event::EventKind;
use studyfrog_core::review::{Rating, after_hint};
use studyfrog_core::uid::Uid;

use crate::input::StepOutput;
use crate::session::Session;

use super::record::{event, item_latency};
use super::transition::show_next;

/// Record the rating for the current item, requeue it when the run asks for that, and move on.
pub(super) fn rate(
    s: &mut Session,
    t: u32,
    item: Option<Uid>,
    rating: Rating,
    out: &mut StepOutput,
) {
    out.dwell_ms = item.map(|_| item_latency(s, t));
    out.events
        .push(event(s, t, item, EventKind::ItemRated(rating)));
    // The event keeps the rating pressed; what is saved and scheduled is one step lower when the hint was
    // opened (DEC-0056), so requeueing and the learn graph see the saved rating too.
    let saved = if s.hint_open {
        after_hint(rating)
    } else {
        rating
    };
    out.saved_rating = s.hint_open.then_some(saved);
    if let Some(uid) = item {
        use crate::learn_path::Back;
        let back = match s.learn.as_mut() {
            Some(path) => crate::learn_path::rate(path, uid, saved),
            None if saved == Rating::Again && s.run.plan.requeue_again => Back::End,
            None => Back::Out,
        };
        match back {
            Back::Out => {}
            Back::End => requeue(s, uid),
            // The item goes in after the next `k` items (the one after the current item is at cursor + 1).
            Back::After(k) => {
                let at = (s.cursor + 1 + k).min(s.queue.len());
                requeue_at(s, uid, at);
            }
        }
    }
    s.cursor += 1;
    show_next(s, t, out);
}

/// Put `uid` at the end of the queue.
fn requeue(s: &mut Session, uid: Uid) {
    let at = s.queue.len();
    requeue_at(s, uid, at);
}

/// Put `uid` into the queue at `at` (at most the queue's length).
fn requeue_at(s: &mut Session, uid: Uid, at: usize) {
    let count = s.requeues.entry(uid).or_insert(0);
    *count = count.saturating_add(1);
    s.queue.insert(at, uid);
}
