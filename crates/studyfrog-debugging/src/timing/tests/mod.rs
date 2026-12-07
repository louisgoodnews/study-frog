use std::sync::{Arc, Mutex};
use std::time::Duration;

use tracing::Subscriber;
use tracing::span::{Attributes, Id};
use tracing_subscriber::Registry;
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};
use tracing_subscriber::registry::LookupSpan;

use crate::timing::{format_timing, time_it};

/// Records the name of each span created.
#[derive(Clone, Default)]
struct Names(Arc<Mutex<Vec<String>>>);

impl<S> Layer<S> for Names
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, attrs: &Attributes<'_>, _id: &Id, _cx: Context<'_, S>) {
        if let Ok(mut names) = self.0.lock() {
            names.push(attrs.metadata().name().to_string());
        }
    }
}

#[test]
fn format_shows_milliseconds_with_three_decimals() {
    assert_eq!(
        format_timing("load", Duration::from_micros(1_500)),
        "load took 1.500 ms"
    );
}

#[test]
fn time_it_returns_the_result_of_the_operation() {
    assert_eq!(time_it("sum", || 2 + 3), 5);
}

#[test]
fn time_it_opens_a_span_around_the_operation() {
    let names = Names::default();
    let subscriber = Registry::default().with(names.clone());
    let result = tracing::subscriber::with_default(subscriber, || time_it("sum", || 2 + 3));
    assert_eq!(result, 5);
    let recorded = names.0.lock().map(|n| n.clone()).unwrap_or_default();
    assert_eq!(recorded, vec!["timed".to_string()]);
}
