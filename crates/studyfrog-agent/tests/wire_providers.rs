#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The requests and answers of DeepSeek, and the names of the new protocols.

#[path = "wire_providers/gemini.rs"]
mod gemini;

use serde_json::Value;
use studyfrog_agent::provider::{HttpResponse, Message, Protocol, Provider, Role, is_local};
use studyfrog_agent::wire::{build_request, parse_reply};

fn provider(protocol: Protocol, url: &str) -> Provider {
    Provider {
        name: "p".into(),
        protocol,
        base_url: url.into(),
        model: "m1".into(),
        allowed: false,
    }
}

fn chat() -> Vec<Message> {
    vec![
        Message {
            role: Role::User,
            content: "hi".into(),
        },
        Message {
            role: Role::Assistant,
            content: "yo".into(),
        },
    ]
}

fn body(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn ok(text: &str) -> HttpResponse {
    HttpResponse {
        headers: Vec::new(),
        status: 200,
        body: text.into(),
    }
}

#[test]
fn deepseek_posts_chat_completions_with_a_bearer_key_and_ignores_the_reasoning() {
    let p = provider(Protocol::DeepSeek, "https://api.deepseek.com/");
    let r = build_request(&p, Some("k1"), "be nice", &chat()).unwrap();
    assert_eq!(r.url, "https://api.deepseek.com/chat/completions");
    assert!(
        r.headers
            .iter()
            .any(|(k, v)| k == "Authorization" && v == "Bearer k1")
    );
    let b = body(&r.body);
    assert_eq!(b["messages"][0]["role"], "system");
    assert_eq!(b["messages"][2]["role"], "assistant");
    assert!(
        build_request(&p, None, "s", &chat()).is_err(),
        "a key is required"
    );
    let reply =
        r#"{"choices":[{"message":{"content":"The answer.","reasoning_content":"let me think"}}]}"#;
    assert_eq!(parse_reply(&p, &ok(reply)).unwrap(), "The answer.");
}

#[test]
fn the_new_protocols_have_names_addresses_and_suggested_models() {
    use studyfrog_agent::provider::{default_base_url, default_models, protocol_from_name};
    assert_eq!(protocol_from_name("gemini"), Some(Protocol::Gemini));
    assert_eq!(protocol_from_name(" deepseek "), Some(Protocol::DeepSeek));
    assert_eq!(
        default_base_url(Protocol::DeepSeek),
        "https://api.deepseek.com"
    );
    assert_eq!(
        default_models(Protocol::DeepSeek),
        ["deepseek-chat", "deepseek-reasoner"]
    );
    assert_eq!(default_models(Protocol::Gemini)[0], "gemini-1.5-flash");
    assert!(default_models(Protocol::Ollama).is_empty());
    assert!(!is_local(&provider(
        Protocol::DeepSeek,
        "https://api.deepseek.com"
    )));
}
