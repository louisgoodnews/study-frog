#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The local MCP listener: its checks, its request reader and whole exchanges over a real socket
//! on 127.0.0.1 (no other network is touched).

#[path = "mcp_http/exchange.rs"]
mod exchange;

use std::io::Cursor;

use studyfrog_net::http_req::read_request;
use studyfrog_net::mcp_http::*;

const TOKEN: &str = "s3cret-token";

#[test]
fn only_the_loopback_address_is_accepted() {
    assert_eq!(loopback_addr("127.0.0.1:8080").unwrap().port(), 8080);
    assert!(loopback_addr("127.0.0.1:0").is_ok());
    for bad in [
        "0.0.0.0:8080",
        "192.168.1.2:80",
        "[::1]:80",
        "localhost:80",
        "8080",
    ] {
        assert!(loopback_addr(bad).is_err(), "{bad}");
    }
}

#[test]
fn host_and_origin_checks() {
    assert!(host_allowed("127.0.0.1:4100", 4100));
    assert!(host_allowed("localhost:4100", 4100));
    assert!(!host_allowed("127.0.0.1:4101", 4100));
    assert!(
        !host_allowed("evil.example:4100", 4100),
        "a rebound name is refused"
    );
    assert!(!host_allowed("127.0.0.1", 4100));
    assert!(origin_allowed("http://localhost:3000"));
    assert!(origin_allowed("https://127.0.0.1"));
    assert!(origin_allowed("http://[::1]:5173"));
    assert!(!origin_allowed("https://evil.example"));
    assert!(!origin_allowed("http://localhost.evil.example"));
    assert!(!origin_allowed("null"));
}

#[test]
fn tokens_are_compared_whole_and_made_fresh() {
    assert!(token_matches(TOKEN, TOKEN));
    assert!(!token_matches("s3cret-tokeN", TOKEN));
    assert!(!token_matches("s3cret", TOKEN));
    assert!(!token_matches("", ""), "an empty token never matches");
    let t = ephemeral_token().unwrap();
    assert_eq!(t.len(), 64);
    assert_ne!(t, ephemeral_token().unwrap());
}

#[test]
fn the_request_reader_keeps_to_its_limits() {
    let raw = "POST /mcp?x=1 HTTP/1.1\r\nHost: a\r\nContent-Length: 2\r\n\r\n{}";
    let req = read_request(&mut Cursor::new(raw)).unwrap();
    assert_eq!(
        (req.method.as_str(), req.path.as_str(), req.body.as_slice()),
        ("POST", "/mcp", b"{}".as_slice())
    );
    let status = |raw: String| read_request(&mut Cursor::new(raw)).unwrap_err().status;
    assert_eq!(
        status("POST /mcp HTTP/1.1\r\nContent-Length: 99999999\r\n\r\n".into()),
        413
    );
    assert_eq!(
        status("POST /mcp HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n".into()),
        501
    );
    assert_eq!(
        status(format!("GET /{} HTTP/1.1\r\n\r\n", "a".repeat(9000))),
        431
    );
    assert_eq!(
        status("POST /mcp HTTP/1.1\r\nContent-Length: 5\r\n\r\n{}".into()),
        400
    );
    assert_eq!(status("hello\r\n\r\n".into()), 400);
}
