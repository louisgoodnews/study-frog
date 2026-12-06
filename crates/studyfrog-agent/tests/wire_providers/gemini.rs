//! The requests and answers of Google Gemini.

use studyfrog_agent::provider::{HttpResponse, Protocol};
use studyfrog_agent::wire::{build_request, parse_reply};

use super::{body, chat, ok, provider};

#[test]
fn gemini_posts_to_generate_content_with_the_key_in_a_header_and_never_in_the_address() {
    let p = provider(
        Protocol::Gemini,
        "https://generativelanguage.googleapis.com/",
    );
    let r = build_request(&p, Some("SECRET-KEY"), "be nice", &chat()).unwrap();
    assert_eq!(
        r.url,
        "https://generativelanguage.googleapis.com/v1beta/models/m1:generateContent"
    );
    assert!(
        !r.url.contains("SECRET-KEY"),
        "the key must not reach a URL log"
    );
    assert!(
        r.headers
            .iter()
            .any(|(k, v)| k == "x-goog-api-key" && v == "SECRET-KEY")
    );
    let b = body(&r.body);
    assert_eq!(b["system_instruction"]["parts"][0]["text"], "be nice");
    assert_eq!(b["contents"][0]["role"], "user");
    assert_eq!(b["contents"][1]["role"], "model");
    assert_eq!(b["contents"][1]["parts"][0]["text"], "yo");
    assert!(b.get("model").is_none(), "the model is in the address");
}

#[test]
fn gemini_without_a_key_is_refused_before_anything_is_sent() {
    let p = provider(
        Protocol::Gemini,
        "https://generativelanguage.googleapis.com",
    );
    let err = build_request(&p, None, "s", &chat()).unwrap_err();
    assert!(err.contains("API key"), "{err}");
}

#[test]
fn gemini_answers_are_joined_and_safety_stops_say_why_without_the_text() {
    let p = provider(
        Protocol::Gemini,
        "https://generativelanguage.googleapis.com",
    );
    let reply = r#"{"candidates":[{"content":{"parts":[{"text":"Hel"},{"text":"lo"}]},"finishReason":"STOP"}]}"#;
    assert_eq!(parse_reply(&p, &ok(reply)).unwrap(), "Hello");
    let safety = r#"{"candidates":[{"finishReason":"SAFETY"}]}"#;
    let err = parse_reply(&p, &ok(safety)).unwrap_err();
    assert!(err.contains("SAFETY"), "{err}");
    let blocked = r#"{"promptFeedback":{"blockReason":"OTHER"},"candidates":[]}"#;
    assert!(parse_reply(&p, &ok(blocked)).unwrap_err().contains("OTHER"));
    let empty = r#"{"candidates":[{"content":{"parts":[]},"finishReason":"STOP"}]}"#;
    assert!(
        parse_reply(&p, &ok(empty))
            .unwrap_err()
            .contains("without any text")
    );
}

#[test]
fn gemini_errors_show_the_providers_message_and_hint_at_rate_limits() {
    let p = provider(
        Protocol::Gemini,
        "https://generativelanguage.googleapis.com",
    );
    let limited = HttpResponse {
        headers: Vec::new(),
        status: 429,
        body: r#"{"error":{"message":"Quota exceeded"}}"#.into(),
    };
    let err = parse_reply(&p, &limited).unwrap_err();
    assert!(
        err.contains("429") && err.contains("Quota exceeded") && err.contains("wait"),
        "{err}"
    );
}
