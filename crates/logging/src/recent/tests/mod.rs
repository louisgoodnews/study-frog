use tracing_subscriber::Registry;
use tracing_subscriber::layer::SubscriberExt;

use crate::recent::{RECENT_LINES, RecentLayer, recent_lines, remember};

#[test]
fn an_event_is_kept_as_level_target_and_message() {
    let subscriber = Registry::default().with(RecentLayer);
    tracing::subscriber::with_default(subscriber, || {
        crate::info!("recent-line-marker-7f3a");
    });
    let found = recent_lines()
        .into_iter()
        .find(|line| line.contains("recent-line-marker-7f3a"));
    let line = found.expect("the event is kept");
    assert!(line.starts_with("INFO "), "{line}");
    assert!(line.ends_with(": recent-line-marker-7f3a"), "{line}");
}

#[test]
fn the_buffer_never_keeps_more_than_its_capacity() {
    for i in 0..RECENT_LINES + 5 {
        remember(format!("bounded-{i}"));
    }
    assert!(recent_lines().len() <= RECENT_LINES);
    assert!(recent_lines().iter().any(|l| l == "bounded-204"));
}
