//! Each sink's formatter, driven through a real fmt layer, hides the listed names.

use std::io;
use std::io::Write;
use std::sync::{Arc, Mutex};

use tracing::{Subscriber, info, info_span};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::{Registry, fmt};

use crate::redact::{PLACEHOLDER, Redacted, RedactingFields, RedactingJson};

/// The bytes a capturing sink has written, shared with the test.
type Captured = Arc<Mutex<Vec<u8>>>;

/// A writer that appends to the shared buffer.
struct Capture(Captured);

impl Write for Capture {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut buffer = self.0.lock().map_err(|_| io::Error::other("poisoned"))?;
        buffer.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A subscriber that writes the human format into `out`, hiding the listed names.
fn human_subscriber(names: &[&str], out: Captured) -> impl Subscriber + Send + Sync {
    let layer = fmt::layer()
        .with_ansi(false)
        .fmt_fields(fields(names))
        .with_writer(move || Capture(out.clone()));
    Registry::default().with(layer)
}

/// A subscriber that writes the JSON format into `out`, hiding the listed names.
fn json_subscriber(names: &[&str], out: Captured) -> impl Subscriber + Send + Sync {
    let layer = fmt::layer()
        .fmt_fields(fields(names))
        .event_format(RedactingJson {
            names: listed(names),
        })
        .with_writer(move || Capture(out.clone()));
    Registry::default().with(layer)
}

/// The field formatter for `names`.
fn fields(names: &[&str]) -> RedactingFields {
    RedactingFields {
        names: listed(names),
    }
}

/// The names as owned strings.
fn listed(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

/// The text written so far.
fn text_of(out: &Captured) -> String {
    let bytes = out.lock().expect("buffer is not poisoned").clone();
    String::from_utf8(bytes).expect("sinks write UTF-8")
}

#[test]
fn human_sink_hides_a_plain_value_under_a_listed_name() {
    let out = Captured::default();
    let subscriber = human_subscriber(&["token"], out.clone());
    tracing::subscriber::with_default(subscriber, || {
        info!(token = "abc123", user = "bob", "signed in");
    });
    let text = text_of(&out);
    assert!(text.contains("token=<redacted>"), "{text}");
    assert!(!text.contains("abc123"), "{text}");
    assert!(text.contains("user=bob"), "{text}");
    assert!(text.contains("signed in"), "{text}");
}

#[test]
fn json_sink_hides_plain_values_under_listed_names_including_numbers() {
    let out = Captured::default();
    let subscriber = json_subscriber(&["token", "pin"], out.clone());
    tracing::subscriber::with_default(subscriber, || {
        info!(token = "abc123", pin = 1234_u64, user = "bob", "signed in");
    });
    let line = text_of(&out);
    assert!(!line.contains("abc123"), "{line}");
    let value: serde_json::Value = serde_json::from_str(line.trim()).expect("one JSON object");
    assert_eq!(value["fields"]["token"], PLACEHOLDER);
    assert_eq!(value["fields"]["pin"], PLACEHOLDER);
    assert_eq!(value["fields"]["user"], "bob");
    assert_eq!(value["fields"]["message"], "signed in");
}

#[test]
fn json_sink_hides_listed_span_fields() {
    let out = Captured::default();
    let subscriber = json_subscriber(&["token"], out.clone());
    tracing::subscriber::with_default(subscriber, || {
        let span = info_span!("login", token = "abc123");
        span.in_scope(|| info!("inside the span"));
    });
    let line = text_of(&out);
    assert!(!line.contains("abc123"), "{line}");
    let value: serde_json::Value = serde_json::from_str(line.trim()).expect("one JSON object");
    let fields = value["spans"][0]["fields"].as_str().expect("span fields");
    assert!(fields.contains("token=<redacted>"), "{fields}");
}

#[test]
fn a_non_listed_field_is_unchanged_in_both_formats() {
    let human = Captured::default();
    let json = Captured::default();
    tracing::subscriber::with_default(human_subscriber(&["token"], human.clone()), || {
        info!(user = "bob", count = 3_u64, "hello");
    });
    tracing::subscriber::with_default(json_subscriber(&["token"], json.clone()), || {
        info!(user = "bob", count = 3_u64, "hello");
    });
    assert!(text_of(&human).contains("user=bob count=3"));
    let value: serde_json::Value =
        serde_json::from_str(text_of(&json).trim()).expect("one JSON object");
    assert_eq!(value["fields"]["user"], "bob");
    assert_eq!(value["fields"]["count"], 3);
}

#[test]
fn no_listed_names_means_no_redaction() {
    let out = Captured::default();
    tracing::subscriber::with_default(human_subscriber(&[], out.clone()), || {
        info!(token = "abc123", "no list");
    });
    assert!(text_of(&out).contains("token=abc123"));
}

#[test]
fn the_wrapper_still_hides_a_value_under_an_unlisted_name() {
    let out = Captured::default();
    tracing::subscriber::with_default(human_subscriber(&["token"], out.clone()), || {
        info!(secret_word = %Redacted("hunter2"), "wrapped");
    });
    let text = text_of(&out);
    assert!(text.contains("secret_word=<redacted>"), "{text}");
    assert!(!text.contains("hunter2"), "{text}");
}
