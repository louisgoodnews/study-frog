#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! DeepSeek (STORY-0084) through the application's real HTTP sender and the worker, against a fake
//! server that answers in DeepSeek's documented wire format, including a refused connection.
//! No real endpoint is contacted.

mod fake_providers;

use std::net::TcpListener;

use fake_providers::{KEY, chat, deepseek_body, provider, serve, tested, worker_with};
use studyfrog_agent::provider::Protocol;
use studyfrog_ui::agent_types::ChatPurpose;

#[test]
fn deepseek_serves_exams_and_prompt_actions_and_rate_limits_end_gracefully() {
    let (addr, seen) = serve(vec![
        ("200 OK", deepseek_body("OK")),
        ("200 OK", deepseek_body("Correct.")),
        ("200 OK", deepseek_body("front,back")),
        (
            "429 Too Many Requests",
            r#"{"error":{"message":"Rate limit reached"}}"#.into(),
        ),
        (
            "429 Too Many Requests",
            r#"{"error":{"message":"Rate limit reached"}}"#.into(),
        ),
        ("503 Service Unavailable", "upstream overloaded".into()),
    ]);
    let p = provider(Protocol::DeepSeek, &addr);
    let mut w = worker_with("deepseek", &p);
    assert!(tested(&mut w, &p).unwrap().contains("works"));
    let exam = format!("{:?}", chat(&mut w, &p, ChatPurpose::Exam));
    assert!(exam.contains("ExamReplied(Ok(\"Correct.\"))"), "{exam}");
    let prompt = format!("{:?}", chat(&mut w, &p, ChatPurpose::Prompt));
    assert!(prompt.contains("Replied(Ok(\"front,back\"))"), "{prompt}");
    let limited = format!("{:?}", chat(&mut w, &p, ChatPurpose::Exam));
    assert!(
        limited.contains("ExamReplied(Err(") && limited.contains("429"),
        "{limited}"
    );
    assert!(
        limited.contains("wait a moment") && !limited.contains(KEY),
        "{limited}"
    );
    let limited = format!("{:?}", chat(&mut w, &p, ChatPurpose::Prompt));
    assert!(
        limited.contains("Replied(Err(") && limited.contains("429"),
        "{limited}"
    );
    assert!(tested(&mut w, &p).unwrap_err().contains("503"));
    let wire = seen.join().unwrap();
    assert!(
        wire.iter()
            .all(|r| r.starts_with("POST /chat/completions ")),
        "{wire:?}"
    );
    assert!(wire.iter().all(|r| r.contains(&format!("Bearer {KEY}"))));
}

#[test]
fn a_provider_that_is_not_running_is_a_sentence_not_a_hang() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    let p = provider(Protocol::DeepSeek, &addr);
    let mut w = worker_with("dead", &p);
    let e = tested(&mut w, &p).unwrap_err();
    assert!(e.contains("connect") && !e.contains(KEY), "{e}");
}
