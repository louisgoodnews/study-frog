//! The `tools/list` and `tools/call` methods: the permitted tools and the result of running one.

use serde_json::{Map, Value, json};

use crate::mcp_types::{
    INVALID_PARAMS, McpContent, McpError, McpPolicy, McpRegistry, mcp_error, tool_permitted,
};

/// Describe the tools the policy permits, with their input schemas and annotations.
pub(super) fn tools_list<C>(reg: &McpRegistry<C>, policy: &McpPolicy) -> Value {
    let tools: Vec<Value> = reg
        .tools
        .iter()
        .filter(|t| tool_permitted(policy, t))
        .map(|t| {
            let schema = serde_json::from_str(t.input_schema).unwrap_or(json!({"type": "object"}));
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": schema,
                "annotations": {
                    "title": t.annotations.title,
                    "readOnlyHint": t.annotations.read_only_hint,
                    "destructiveHint": t.annotations.destructive_hint,
                    "idempotentHint": t.annotations.idempotent_hint,
                    "openWorldHint": t.annotations.open_world_hint,
                },
            })
        })
        .collect();
    json!({"tools": tools})
}

/// The MCP result that carries one text content.
fn content_result(c: &McpContent) -> Value {
    json!({"content": [{"type": "text", "text": c.text}], "isError": c.is_error})
}

/// The MCP result of a failed tool: the message, marked as an error.
fn text_error(text: String) -> Value {
    content_result(&McpContent {
        text,
        is_error: true,
    })
}

/// Run the tool named in `params` with its `arguments`, unless the policy forbids it.
pub(super) fn tools_call<C>(
    reg: &McpRegistry<C>,
    policy: &McpPolicy,
    ctx: &mut C,
    params: &Value,
) -> Result<Value, McpError> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| mcp_error(INVALID_PARAMS, "a tool call needs a name"))?;
    let tool = reg
        .tools
        .iter()
        .find(|t| t.name == name)
        .ok_or_else(|| mcp_error(INVALID_PARAMS, format!("no tool {name}")))?;
    if !tool_permitted(policy, tool) {
        return Ok(text_error(format!(
            "{name} is not allowed: the server was started without permission to change the vault"
        )));
    }
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));
    if !args.is_object() {
        return Err(mcp_error(INVALID_PARAMS, "arguments must be an object"));
    }
    Ok(match (tool.call)(ctx, &args) {
        Ok(content) => content_result(&content),
        Err(e) => text_error(e.message),
    })
}
