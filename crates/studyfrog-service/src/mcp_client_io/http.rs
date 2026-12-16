//! The Streamable HTTP transport for an MCP server: one POST per request, carrying the session id the server gave.

use serde_json::Value;
use studyfrog_agent::mcp_client::{client_request, http_messages, response_for};
use studyfrog_agent::mcp_types::PROTOCOL_VERSION;
use studyfrog_agent::provider::{HttpRequest, HttpResponse, Transport};

/// Sends one HTTP POST with a JSON-RPC body, the protocol headers, and the session id when there is one.
pub(super) fn http_post(
    transport: Transport,
    url: &str,
    session: Option<&str>,
    body: String,
) -> Result<HttpResponse, String> {
    let mut headers = vec![
        ("Content-Type".to_owned(), "application/json".to_owned()),
        (
            "Accept".to_owned(),
            "application/json, text/event-stream".to_owned(),
        ),
        (
            "MCP-Protocol-Version".to_owned(),
            PROTOCOL_VERSION.to_owned(),
        ),
    ];
    headers.extend(session.map(|s| ("Mcp-Session-Id".to_owned(), s.to_owned())));
    let request = HttpRequest {
        url: url.to_owned(),
        headers,
        body,
        timeout_secs: 30,
    };
    transport(&request)
}

/// Send one request over HTTP (with the session the server gave, if any) and read its answer, plain
/// JSON or server-sent events; also the session id the answer names.
pub fn http_request(
    transport: Transport,
    (url, session): (&str, Option<&str>),
    (id, method, params): (u64, &str, &Value),
) -> Result<(Value, Option<String>), String> {
    let response = http_post(transport, url, session, client_request(id, method, params))?;
    if !(200..300).contains(&response.status) {
        return Err(format!(
            "the server answered with status {}",
            response.status
        ));
    }
    let named = response
        .headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("mcp-session-id"))
        .map(|(_, v)| v.clone());
    let answer = http_messages(&response.body)
        .iter()
        .find_map(|m| response_for(m, id))
        .unwrap_or_else(|| Err("the server's answer holds no result".to_owned()))?;
    Ok((answer, named))
}
