//! Whole exchanges over a real loopback socket: a listener serving one connection per request.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use studyfrog_agent::mcp_types::{McpPolicy, registry_new};
use studyfrog_net::mcp_http::*;

use super::TOKEN;

/// Send raw requests to a listener serving one connection each; the raw answers.
fn exchange(requests: Vec<String>) -> Vec<String> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let n = requests.len();
    let server = std::thread::spawn(move || {
        let guard = HttpGuard {
            token: TOKEN.into(),
            port,
        };
        let reg = registry_new::<()>("studyfrog", "test");
        serve(
            &listener,
            &guard,
            &reg,
            &McpPolicy::default(),
            &mut (),
            Some(n),
        );
    });
    let answers = requests
        .into_iter()
        .map(|r| {
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            s.write_all(r.replace("PORT", &port.to_string()).as_bytes())
                .unwrap();
            let mut got = String::new();
            s.read_to_string(&mut got).unwrap();
            got
        })
        .collect();
    server.join().unwrap();
    answers
}

fn post(headers: &str, body: &str) -> String {
    format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:PORT\r\n{headers}Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

#[test]
fn whole_exchanges_over_a_local_socket() {
    let auth = format!("Authorization: Bearer {TOKEN}\r\n");
    let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#;
    let answers = exchange(vec![
        post(&auth, init),
        post(
            &auth,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        ),
        post("", init),
        post("Authorization: Bearer wrong\r\n", init),
        post(&format!("{auth}Origin: https://evil.example\r\n"), init),
        post(&auth, init).replace("Host: 127.0.0.1:PORT", "Host: attacker.example:PORT"),
        format!("GET /mcp HTTP/1.1\r\nHost: 127.0.0.1:PORT\r\n{auth}\r\n"),
        post(&auth, init).replace("POST /mcp", "POST /other"),
        post(
            &format!("{auth}Origin: http://localhost:3000\r\n"),
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        ),
    ]);
    let status = |i: usize| answers[i].lines().next().unwrap().to_owned();
    assert_eq!(status(0), "HTTP/1.1 200 OK");
    let body = answers[0].split("\r\n\r\n").nth(1).unwrap();
    let v: serde_json::Value = serde_json::from_str(body).unwrap();
    assert_eq!(v["result"]["serverInfo"]["name"], "studyfrog");
    assert!(answers[0].contains("Content-Type: application/json"));
    assert_eq!(status(1), "HTTP/1.1 202 Accepted");
    assert_eq!(status(2), "HTTP/1.1 401 Unauthorized");
    assert!(answers[2].contains("WWW-Authenticate: Bearer"));
    assert_eq!(status(3), "HTTP/1.1 401 Unauthorized");
    assert_eq!(status(4), "HTTP/1.1 403 Forbidden");
    assert_eq!(status(5), "HTTP/1.1 403 Forbidden");
    assert_eq!(status(6), "HTTP/1.1 405 Method Not Allowed");
    assert!(answers[6].contains("Allow: POST"));
    assert_eq!(status(7), "HTTP/1.1 404 Not Found");
    assert_eq!(
        status(8),
        "HTTP/1.1 200 OK",
        "a page on this machine may call it"
    );
}
