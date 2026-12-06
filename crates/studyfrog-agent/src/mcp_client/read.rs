//! Reads the results a server sends back: its tools, names, info, call text and HTTP messages.

use serde_json::{Value, json};

use super::RemoteTool;

/// The boolean hint `key` of a tool's `annotations`, `false` when it is missing.
fn hint(v: &Value, key: &str) -> bool {
    v.get("annotations")
        .and_then(|a| a.get(key))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// The tools of a `tools/list` result. A tool without annotations counts as changing things.
pub fn tools_of(result: &Value) -> Vec<RemoteTool> {
    let list = result.get("tools").and_then(Value::as_array);
    list.into_iter()
        .flatten()
        .filter_map(|t| {
            Some(RemoteTool {
                name: t.get("name")?.as_str()?.to_owned(),
                description: t
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                input_schema: t
                    .get("inputSchema")
                    .cloned()
                    .unwrap_or(json!({"type": "object"})),
                read_only: hint(t, "readOnlyHint"),
                destructive: hint(t, "destructiveHint"),
            })
        })
        .collect()
}

/// The `field` of every entry of the list `key` of a result.
pub fn names_of(result: &Value, key: &str, field: &str) -> Vec<String> {
    let list = result.get(key).and_then(Value::as_array);
    list.into_iter()
        .flatten()
        .filter_map(|r| r.get(field).and_then(Value::as_str).map(str::to_owned))
        .collect()
}

/// `name version` from an `initialize` result.
pub fn info_of(result: &Value) -> String {
    let info = result.get("serverInfo");
    let word = |k: &str| {
        info.and_then(|i| i.get(k))
            .and_then(Value::as_str)
            .unwrap_or("")
    };
    format!("{} {}", word("name"), word("version"))
        .trim()
        .to_owned()
}

/// The text of a `tools/call` result and whether it is an error.
pub fn call_text(result: &Value) -> (String, bool) {
    let parts = result.get("content").and_then(Value::as_array);
    let text: Vec<&str> = parts
        .into_iter()
        .flatten()
        .filter_map(|c| c.get("text").and_then(Value::as_str))
        .collect();
    let error = result
        .get("isError")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    (text.join("\n"), error)
}

/// The JSON-RPC messages in an HTTP answer's body: plain JSON, or the `data:` lines of server-sent
/// events.
pub fn http_messages(body: &str) -> Vec<Value> {
    if let Ok(v) = serde_json::from_str::<Value>(body.trim()) {
        return vec![v];
    }
    body.lines()
        .filter_map(|l| l.strip_prefix("data:"))
        .filter_map(|d| serde_json::from_str(d.trim()).ok())
        .collect()
}
