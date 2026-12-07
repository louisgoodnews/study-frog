//! Routes one method name to the handler that answers it.

use serde_json::{Value, json};

use super::initialize::initialize;
use super::prompts::{prompts_get, prompts_list};
use super::resources::{resources_list, resources_read};
use super::tools::{tools_call, tools_list};
use crate::mcp_types::{METHOD_NOT_FOUND, McpError, McpPolicy, McpRegistry, mcp_error};

/// Run the handler of `method` with its `params`. A notification answers `Null`, which the caller drops.
pub(super) fn dispatch<C>(
    reg: &McpRegistry<C>,
    policy: &McpPolicy,
    ctx: &mut C,
    method: &str,
    params: &Value,
) -> Result<Value, McpError> {
    match method {
        "initialize" => Ok(initialize(reg)),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(tools_list(reg, policy)),
        "tools/call" => tools_call(reg, policy, ctx, params),
        "resources/list" => Ok(resources_list(reg, true)),
        "resources/templates/list" => Ok(resources_list(reg, false)),
        "resources/read" => resources_read(reg, ctx, params),
        "prompts/list" => Ok(prompts_list(reg)),
        "prompts/get" => prompts_get(reg, ctx, params),
        m if m.starts_with("notifications/") => Ok(Value::Null),
        m => Err(mcp_error(METHOD_NOT_FOUND, format!("no method {m}"))),
    }
}
