//! The request checks of the localhost MCP listener: path, Host, Origin, bearer token, method and content type.

use super::{HttpGuard, MCP_PATH, host_allowed, origin_allowed, token_matches};
use crate::http_req::{HttpReq, Refusal, header};

/// A refusal with its status and a sentence for the client.
fn refuse(status: u16, reason: &str) -> Refusal {
    Refusal {
        status,
        reason: reason.to_owned(),
    }
}

/// Whether the request may reach the server; else the status to refuse it with.
pub fn check(req: &HttpReq, guard: &HttpGuard) -> Result<(), Refusal> {
    if req.path != MCP_PATH {
        return Err(refuse(404, "the MCP endpoint is /mcp"));
    }
    if !header(req, "host").is_some_and(|h| host_allowed(h, guard.port)) {
        return Err(refuse(
            403,
            "the Host header must name 127.0.0.1 or localhost and this port",
        ));
    }
    if header(req, "origin").is_some_and(|o| !origin_allowed(o)) {
        return Err(refuse(403, "requests from other origins are refused"));
    }
    let bearer = header(req, "authorization").and_then(|a| {
        a.strip_prefix("Bearer ")
            .or_else(|| a.strip_prefix("bearer "))
    });
    if !bearer.is_some_and(|t| token_matches(t.trim(), &guard.token)) {
        return Err(refuse(401, "a valid bearer token is required"));
    }
    if req.method != "POST" {
        return Err(refuse(
            405,
            "only POST is served (no server-sent event stream)",
        ));
    }
    let json = header(req, "content-type").is_some_and(|c| c.starts_with("application/json"));
    if !json {
        return Err(refuse(415, "send the message as application/json"));
    }
    Ok(())
}
