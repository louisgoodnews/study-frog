//! Turns the stored reviews and views of one item into the events the familiarity model reads.

use studyfrog_report::familiarity::FamEvent;
use studyfrog_store::reviews::TimedReview;

/// The familiarity events of one item: its ratings with their answer times, then its views.
pub(crate) fn events_of(
    reviews: Option<&Vec<TimedReview>>,
    views: Option<&Vec<studyfrog_core::views::ViewEvent>>,
) -> Vec<FamEvent> {
    let rated = reviews
        .into_iter()
        .flatten()
        .map(|(r, t)| FamEvent::Rating {
            at: r.at,
            rating: r.rating,
            answer_ms: t.map(|t| t.0),
            expected_ms: t.map(|t| t.1),
        });
    let seen = views.into_iter().flatten().map(|v| FamEvent::View {
        at: v.at,
        active_ms: v.active_ms,
        expected_ms: v.expected_ms,
    });
    rated.chain(seen).collect()
}
