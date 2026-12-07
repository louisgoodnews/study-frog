//! The router of the Model Context Protocol server: one JSON-RPC 2.0 message in, at most one out. Pure
//! and without I/O; the transport (standard input and output, say) lives with the application.

mod dispatch;
mod initialize;
mod prompts;
mod resources;
mod tools;

use serde_json::{Value, json};

use self::dispatch::dispatch;
use crate::mcp_types::{INVALID_REQUEST, McpError, McpPolicy, McpRegistry, PARSE_ERROR, mcp_error};

/// MCP: a resource that does not exist.
pub const RESOURCE_NOT_FOUND: i64 = -32002;

/// Answer one message. `None` means nothing is sent back (a notification).
pub fn handle_line<C>(
    reg: &McpRegistry<C>,
    policy: &McpPolicy,
    ctx: &mut C,
    line: &str,
) -> Option<String> {
    let reply = match serde_json::from_str::<Value>(line) {
        Ok(message) => handle_message(reg, policy, ctx, &message),
        Err(_) => Some(failure(
            &Value::Null,
            &mcp_error(PARSE_ERROR, "the message is not JSON"),
        )),
    };
    reply.map(|v| v.to_string())
}

/// Answer one parsed message.
pub fn handle_message<C>(
    reg: &McpRegistry<C>,
    policy: &McpPolicy,
    ctx: &mut C,
    message: &Value,
) -> Option<Value> {
    let id = message.get("id").cloned();
    let method = message.get("method").and_then(Value::as_str);
    let valid = message.get("jsonrpc").and_then(Value::as_str) == Some("2.0");
    let (true, Some(method)) = (valid, method) else {
        let why = mcp_error(INVALID_REQUEST, "not a JSON-RPC 2.0 request");
        return Some(failure(&id.unwrap_or(Value::Null), &why));
    };
    let params = message.get("params").unwrap_or(&Value::Null);
    let outcome = dispatch(reg, policy, ctx, method, params);
    let id = id?;
    Some(match outcome {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err(e) => failure(&id, &e),
    })
}

/// The JSON-RPC error reply for the request `id`.
fn failure(id: &Value, e: &McpError) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": e.code, "message": e.message}})
}
