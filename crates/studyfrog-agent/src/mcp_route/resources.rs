//! The `resources/list`, `resources/templates/list` and `resources/read` methods.

use serde_json::{Value, json};

use super::RESOURCE_NOT_FOUND;
use crate::mcp_types::{INVALID_PARAMS, McpError, McpRegistry, mcp_error};
use crate::mcp_uri::{is_fixed, match_template};

/// List the fixed resources when `fixed` is true, otherwise the resource templates.
pub(super) fn resources_list<C>(reg: &McpRegistry<C>, fixed: bool) -> Value {
    let chosen = reg
        .resources
        .iter()
        .filter(|r| is_fixed(r.uri_template) == fixed);
    if fixed {
        let list: Vec<Value> = chosen
            .map(|r| json!({"uri": r.uri_template, "name": r.name, "description": r.description, "mimeType": r.mime_type}))
            .collect();
        return json!({"resources": list});
    }
    let list: Vec<Value> = chosen
        .map(|r| json!({"uriTemplate": r.uri_template, "name": r.name, "description": r.description, "mimeType": r.mime_type}))
        .collect();
    json!({"resourceTemplates": list})
}

/// Read the resource that the `uri` in `params` names, with the parts of the template it matched.
pub(super) fn resources_read<C>(
    reg: &McpRegistry<C>,
    ctx: &mut C,
    params: &Value,
) -> Result<Value, McpError> {
    let uri = params
        .get("uri")
        .and_then(Value::as_str)
        .ok_or_else(|| mcp_error(INVALID_PARAMS, "reading a resource needs a uri"))?;
    let hit = reg
        .resources
        .iter()
        .find_map(|r| match_template(r.uri_template, uri).map(|parts| (r, parts)));
    let Some((resource, parts)) = hit else {
        return Err(mcp_error(
            RESOURCE_NOT_FOUND,
            format!("no resource at {uri}"),
        ));
    };
    let c = (resource.read)(ctx, uri, &parts)?;
    let contents: Vec<Value> = std::iter::once(&c)
        .chain(&c.more)
        .map(|c| json!({"uri": c.uri, "mimeType": c.mime_type, "text": c.text}))
        .collect();
    Ok(json!({"contents": contents}))
}
