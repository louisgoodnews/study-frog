use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tracing::level_filters::LevelFilter;
use tracing::{Event, Subscriber};
use tracing_subscriber::Registry;
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};

use crate::handle::{current_rules, level_for, open, set_directives};
use crate::live::LiveFilter;
use crate::scope::Site;
use crate::{Rule, Scope, ScopeFilter};

/// Counts the events that pass the filter it is wrapped in.
struct Count(Arc<AtomicUsize>);

impl<S: Subscriber> Layer<S> for Count {
    fn on_event(&self, _event: &Event<'_>, _cx: Context<'_, S>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

fn info_handle() -> crate::LogHandle {
    open(ScopeFilter {
        rules: Vec::new(),
        default: LevelFilter::INFO,
    })
}

#[test]
fn a_directive_changes_the_level_of_its_scope() {
    let handle = info_handle();
    let site = Site {
        module: Some("my_crate::parser"),
        file: None,
    };
    assert_eq!(level_for(&handle, &site), LevelFilter::INFO);
    set_directives(&handle, "my_crate::parser=trace").expect("valid directive");
    assert_eq!(level_for(&handle, &site), LevelFilter::TRACE);
    let other = Site {
        module: Some("my_crate::lexer"),
        file: None,
    };
    assert_eq!(level_for(&handle, &other), LevelFilter::INFO);
}

#[test]
fn an_invalid_directive_changes_nothing() {
    let handle = info_handle();
    set_directives(&handle, "my_crate=warn").expect("valid directive");
    let before = current_rules(&handle);
    assert!(set_directives(&handle, "=debug").is_err());
    assert_eq!(current_rules(&handle), before);
    assert_eq!(
        before,
        vec![Rule {
            scope: Scope::Crate("my_crate".into()),
            level: LevelFilter::WARN,
        }]
    );
}

#[test]
fn a_change_reaches_a_running_subscriber() {
    let handle = info_handle();
    let hits = Arc::new(AtomicUsize::new(0));
    let live = LiveFilter {
        shared: handle.shared.clone(),
    };
    let subscriber = Registry::default().with(Count(hits.clone()).with_filter(live));
    tracing::subscriber::with_default(subscriber, || change_reaches(&handle, &hits));
}

/// Logs before and after a directive change, checking the count after each.
fn change_reaches(handle: &crate::LogHandle, hits: &AtomicUsize) {
    log_filtered_event();
    assert_hits(hits, 0);
    set_directives(handle, "studyfrog_logging=debug").expect("valid directive");
    log_passing_event();
    assert_hits(hits, 1);
}

/// Emits the debug event that the start-up rules filter out.
fn log_filtered_event() {
    tracing::debug!("filtered at start-up");
}

/// Emits the debug event that passes once the directive is set.
fn log_passing_event() {
    tracing::debug!("passes after the change");
}

/// Checks how many events the counting layer has seen.
fn assert_hits(hits: &AtomicUsize, expected: usize) {
    assert_eq!(hits.load(Ordering::SeqCst), expected);
}
