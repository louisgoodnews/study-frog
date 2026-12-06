//! The test tools: their annotations, their handlers and the constructor that registers them.

use serde_json::Value;
use studyfrog_agent::mcp_types::{McpContent, McpError, McpTool, McpToolAnnotations, mcp_error};

use super::Ctx;

/// A read-only tool.
pub const READ: McpToolAnnotations = McpToolAnnotations {
    title: "Read",
    read_only_hint: true,
    destructive_hint: false,
    idempotent_hint: true,
    open_world_hint: false,
};
/// A tool that changes something, without destroying it.
pub const WRITE: McpToolAnnotations = McpToolAnnotations {
    title: "Write",
    read_only_hint: false,
    destructive_hint: false,
    idempotent_hint: false,
    open_world_hint: false,
};
/// A tool that destroys data.
pub const WIPE: McpToolAnnotations = McpToolAnnotations {
    title: "Wipe",
    read_only_hint: false,
    destructive_hint: true,
    idempotent_hint: false,
    open_world_hint: false,
};

/// Echoes the `text` argument back, or "nothing" when it is missing.
pub fn echo(_: &mut Ctx, args: &Value) -> Result<McpContent, McpError> {
    let text = args
        .get("text")
        .and_then(Value::as_str)
        .unwrap_or("nothing");
    Ok(McpContent {
        text: text.to_owned(),
        is_error: false,
    })
}

/// Counts one change in the context and reports the new count.
pub fn change(c: &mut Ctx, _: &Value) -> Result<McpContent, McpError> {
    c.changes += 1;
    Ok(McpContent {
        text: format!("changes: {}", c.changes),
        is_error: false,
    })
}

/// Always fails, with the error "the vault is closed".
pub fn fails(_: &mut Ctx, _: &Value) -> Result<McpContent, McpError> {
    Err(mcp_error(-1, "the vault is closed"))
}

/// A test tool with the given name, annotations and handler.
pub fn tool(
    name: &'static str,
    a: McpToolAnnotations,
    call: fn(&mut Ctx, &Value) -> Result<McpContent, McpError>,
) -> McpTool<Ctx> {
    McpTool {
        name,
        description: "a test tool",
        input_schema: r#"{"type":"object","properties":{"text":{"type":"string"}}}"#,
        annotations: a,
        staged: false,
        call,
    }
}
