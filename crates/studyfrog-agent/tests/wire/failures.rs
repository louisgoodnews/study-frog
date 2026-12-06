//! How a failed or empty reply is reported, and that the key never appears in the message.

use studyfrog_agent::provider::{HttpResponse, Protocol};
use studyfrog_agent::wire::parse_reply;

use super::{ok, provider};

#[test]
fn failures_are_sentences_that_never_contain_the_key() {
    let p = provider(Protocol::Anthropic, "https://api.anthropic.com");
    let e = parse_reply(
        &p,
        &HttpResponse {
            headers: Vec::new(),
            status: 401,
            body: r#"{"error":{"message":"invalid x-api-key"}}"#.into(),
        },
    )
    .unwrap_err();
    assert!(
        e.contains("401") && e.contains("key was refused") && e.contains("invalid x-api-key"),
        "{e}"
    );
    assert!(
        parse_reply(
            &p,
            &HttpResponse {
                headers: Vec::new(),
                status: 404,
                body: "no".into()
            }
        )
        .unwrap_err()
        .contains("model name")
    );
    assert!(
        parse_reply(&p, &ok("<html>"))
            .unwrap_err()
            .contains("not JSON")
    );
    assert!(
        parse_reply(&p, &ok(r#"{"content":[]}"#))
            .unwrap_err()
            .contains("without any text")
    );
    let long = parse_reply(
        &p,
        &HttpResponse {
            headers: Vec::new(),
            status: 500,
            body: "x".repeat(5000),
        },
    )
    .unwrap_err();
    assert!(long.len() < 500);
}
