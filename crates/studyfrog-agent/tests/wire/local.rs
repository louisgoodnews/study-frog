//! Which servers count as local, and which need permission before anything is sent to them.

use studyfrog_agent::provider::{Protocol, host_of, is_local, may_send};

use super::provider;

#[test]
fn local_servers_are_recognised_and_remote_ones_need_permission() {
    for (url, host) in [
        ("https://api.openai.com/v1", "api.openai.com"),
        ("http://localhost:11434", "localhost"),
        ("http://[::1]:8080/x", "::1"),
        ("http://u:p@host:1/", "host"),
    ] {
        assert_eq!(host_of(url), host);
    }
    let mut p = provider(Protocol::Ollama, "http://localhost:11434");
    assert!(is_local(&p) && may_send(&p));
    p.base_url = "https://ollama.example.com".into();
    assert!(!is_local(&p) && !may_send(&p));
    p.allowed = true;
    assert!(may_send(&p));
    assert!(
        !is_local(&provider(Protocol::Ollama, "http://localhost.evil.com")),
        "only the exact host counts"
    );
}
