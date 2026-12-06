#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Gemini (STORY-0083) through the application's real HTTP sender and the worker, against a fake
//! server that answers in Gemini's documented wire format. No real endpoint is contacted.

mod fake_providers;

use fake_providers::{KEY, chat, gemini_body, provider, serve, tested, worker_with};
use studyfrog_agent::provider::Protocol;
use studyfrog_ui::agent_types::ChatPurpose;

#[test]
fn gemini_is_tested_and_asked_over_http_with_its_path_and_key_header() {
    let (addr, seen) = serve(vec![
        ("200 OK", gemini_body("OK")),
        ("200 OK", gemini_body("Spacing spreads reviews out.")),
        (
            "400 Bad Request",
            format!(r#"{{"error":{{"message":"API key not valid: {KEY}"}}}}"#),
        ),
    ]);
    let p = provider(Protocol::Gemini, &addr);
    let mut w = worker_with("gemini", &p);
    assert!(tested(&mut w, &p).unwrap().contains("works"));
    let answer = format!("{:?}", chat(&mut w, &p, ChatPurpose::Exam));
    assert!(
        answer.contains("ExamReplied(Ok(\"Spacing spreads reviews out.\"))"),
        "{answer}"
    );
    let e = tested(&mut w, &p).unwrap_err();
    assert!(e.contains("400") && !e.contains(KEY), "{e}");
    let wire = seen.join().unwrap();
    assert!(
        wire[0].starts_with("POST /v1beta/models/gemini-1.5-flash:generateContent "),
        "{}",
        wire[0]
    );
    assert!(
        wire.iter()
            .all(|r| r.to_lowercase().contains(&format!("x-goog-api-key: {KEY}")))
    );
    assert!(
        wire.iter()
            .all(|r| !r.split_once('\n').unwrap().0.contains(KEY)),
        "no key in the URL"
    );
}
