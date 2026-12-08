//! The `prompts/list` and `prompts/get` methods: the prompts the server offers and their messages.

use serde_json::{Map, Value, json};

use crate::mcp_types::{INTERNAL_ERROR, INVALID_PARAMS, McpError, McpRegistry, mcp_error};

/// List the prompts with their names, descriptions and arguments.
pub(super) fn prompts_list<C>(reg: &McpRegistry<C>) -> Value {
    let list: Vec<Value> = reg
        .prompts
        .iter()
        .map(|p| {
            let arguments: Vec<Value> = p
                .arguments
                .iter()
                .map(|a| json!({"name": a.name, "description": a.description, "required": a.required}))
                .collect();
            json!({"name": p.name, "description": p.description, "arguments": arguments})
        })
        .collect();
    json!({"prompts": list})
}

/// Build the messages of the prompt that `params` names, after checking its required arguments.
pub(super) fn prompts_get<C>(
    reg: &McpRegistry<C>,
    ctx: &mut C,
    params: &Value,
) -> Result<Value, McpError> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| mcp_error(INVALID_PARAMS, "a prompt request needs a name"))?;
    let prompt = reg
        .prompts
        .iter()
        .find(|p| p.name == name)
        .ok_or_else(|| mcp_error(INVALID_PARAMS, format!("no prompt {name}")))?;
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));
    if let Some(missing) = prompt
        .arguments
        .iter()
        .find(|a| a.required && args.get(a.name).is_none())
    {
        return Err(mcp_error(
            INVALID_PARAMS,
            format!("the argument {} is required", missing.name),
        ));
    }
    let messages = (prompt.get)(ctx, &args).map_err(|e| mcp_error(INTERNAL_ERROR, e.message))?;
    let list: Vec<Value> = messages
        .iter()
        .map(|m| json!({"role": m.role, "content": {"type": "text", "text": m.text}}))
        .collect();
    Ok(json!({"description": prompt.description, "messages": list}))
}
