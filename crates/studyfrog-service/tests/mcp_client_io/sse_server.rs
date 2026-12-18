use super::*;

/// A Streamable HTTP server that hands out a session on `initialize` and wants it back on every
/// later message, and answers with server-sent events.
pub(super) fn sse_server(req: &HttpRequest) -> Result<HttpResponse, String> {
    let v: Value = serde_json::from_str(&req.body).unwrap();
    let header = |name: &str| {
        req.headers
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    };
    assert!(header("Accept").unwrap().contains("text/event-stream"));
    let method = v["method"].as_str().unwrap();
    if method != "initialize" && header("Mcp-Session-Id") != Some("s-1") {
        return answer(400, "no session".into(), Vec::new());
    }
    let result = match method {
        "initialize" => json!({"serverInfo": {"name": "web", "version": "1"}}),
        "notifications/initialized" => return answer(202, String::new(), Vec::new()),
        "tools/list" => {
            json!({"tools": [{"name": "search", "annotations": {"readOnlyHint": true}}]})
        }
        "tools/call" => json!({"content": [{"type": "text", "text": "3 papers"}]}),
        _ => {
            let e =
                json!({"jsonrpc": "2.0", "id": v["id"], "error": {"code": -1, "message": "no"}});
            return answer(200, e.to_string(), Vec::new());
        }
    };
    let event = json!({"jsonrpc": "2.0", "id": v["id"], "result": result});
    let session = vec![("mcp-session-id".to_owned(), "s-1".to_owned())];
    answer(200, format!("event: message\ndata: {event}\n\n"), session)
}

#[test]
pub(super) fn an_http_server_needs_consent_when_remote_and_reads_server_sent_events() {
    let mut s = McpServer {
        name: "web".into(),
        transport: McpTransport::Http {
            url: "https://tools.example.org/mcp".into(),
        },
        enabled: true,
        trust_read_only: true,
        allowed: false,
    };
    let refused = discover_server(&s, Some(sse_server)).unwrap_err();
    assert!(refused.contains("until you allow it"), "{refused}");
    s.allowed = true;
    let found = discover_server(&s, Some(sse_server)).unwrap();
    assert_eq!((found.info.as_str(), found.tools.len()), ("web 1", 1));
    let ran = call_server_tool(&s, Some(sse_server), "search", &json!({})).unwrap();
    assert_eq!(ran.0, "3 papers");
    assert!(
        discover_server(&s, None)
            .unwrap_err()
            .contains("cannot reach the network")
    );
}
