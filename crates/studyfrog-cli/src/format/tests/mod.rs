use serde_json::json;

use crate::error::command_error;
use crate::format::{Outcome, OutputFormat, outcome, render, render_error};

fn sample() -> Outcome {
    outcome("human text", json!({ "key": "value" }))
}

#[test]
fn text_format_prints_the_text() {
    assert_eq!(render(&sample(), OutputFormat::Text), "human text");
}

#[test]
fn json_format_prints_the_data_as_valid_json() {
    let text = render(&sample(), OutputFormat::Json);
    let parsed: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
    assert_eq!(parsed, json!({ "key": "value" }));
}

#[test]
fn text_errors_start_with_error() {
    let error = command_error("missing file");
    assert_eq!(
        render_error(&error, OutputFormat::Text),
        "error: missing file"
    );
}

#[test]
fn json_errors_are_an_object_with_an_error_key() {
    let error = command_error("missing file");
    let parsed: serde_json::Value =
        serde_json::from_str(&render_error(&error, OutputFormat::Json)).expect("valid JSON");
    assert_eq!(parsed, json!({ "error": "missing file" }));
}
