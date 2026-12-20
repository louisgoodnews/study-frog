//! Turns the stored reviews and views of one item into the events the familiarity model reads.

use studyfrog_core::time::UnixMs;
use studyfrog_report::familiarity::FamEvent;
use studyfrog_store::reviews::TimedReview;

/// The familiarity events of one item: its ratings with their answer times, the hints opened for some of them, then
/// its views.
pub(crate) fn events_of(
    reviews: Option<&Vec<TimedReview>>,
    hints: Option<&Vec<UnixMs>>,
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
    let hinted = hints
        .into_iter()
        .flatten()
        .map(|at| FamEvent::Hint { at: *at });
    let seen = views.into_iter().flatten().map(|v| FamEvent::View {
        at: v.at,
        active_ms: v.active_ms,
        expected_ms: v.expected_ms,
    });
    rated.chain(hinted).chain(seen).collect()
}
