use std::sync::{Arc, Mutex};

use tracing::span::{Attributes, Id};
use tracing::{Event, Subscriber};
use tracing_subscriber::Registry;
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};
use tracing_subscriber::registry::LookupSpan;

use crate::{Level, command_span, request_span};

/// Records each new span with its request or command ID, and each event that runs inside one.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<String>>>);

/// Appends one line to the log.
fn push(log: &Log, line: String) {
    if let Ok(mut lines) = log.0.lock() {
        lines.push(line);
    }
}

/// The lines recorded so far.
fn recorded(log: &Log) -> Vec<String> {
    log.0.lock().map(|lines| lines.clone()).unwrap_or_default()
}

impl<S> Layer<S> for Log
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, attrs: &Attributes<'_>, _id: &Id, _cx: Context<'_, S>) {
        let name = attrs.metadata().name();
        if name == "request" || name == "command" {
            push(self, format!("span {name}"));
        }
    }

    fn on_event(&self, event: &Event<'_>, cx: Context<'_, S>) {
        let inside = cx
            .event_scope(event)
            .is_some_and(|scope| scope.from_root().any(|span| span.name() == "request"));
        if inside {
            push(self, "event in request".to_string());
        }
    }
}

#[test]
fn an_event_inside_a_request_span_is_inside_the_request() {
    let log = Log::default();
    let subscriber = Registry::default().with(log.clone());
    tracing::subscriber::with_default(subscriber, || {
        let span = request_span("r-7");
        let _guard = span.enter();
        tracing::event!(Level::INFO, "handled");
    });
    assert_eq!(recorded(&log), vec!["span request", "event in request"]);
}

#[test]
fn an_event_outside_any_request_span_is_not_inside_one() {
    let log = Log::default();
    let subscriber = Registry::default().with(log.clone());
    tracing::subscriber::with_default(subscriber, || {
        tracing::event!(Level::INFO, "no request here");
    });
    assert!(recorded(&log).is_empty());
}

#[test]
fn command_spans_are_recorded_too() {
    let log = Log::default();
    let subscriber = Registry::default().with(log.clone());
    tracing::subscriber::with_default(subscriber, || {
        let _span = command_span("c-1").entered();
    });
    assert_eq!(recorded(&log), vec!["span command"]);
}
