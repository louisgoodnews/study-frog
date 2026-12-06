//! Reading the answers of the Ollama service: its version and the list of models it has.

use serde_json::Value;

/// A model the service has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    /// The tag, such as `qwen2.5:1.5b`.
    pub name: String,
    /// Size on disk in bytes, as the service reports it.
    pub size_bytes: Option<u64>,
    /// Parameter count as the service reports it.
    pub parameter_size: Option<String>,
    /// Quantization as the service reports it.
    pub quantization: Option<String>,
}

/// The version from `/api/version`.
pub fn parse_version(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    v.get("version")?.as_str().map(str::to_owned)
}

/// The models from `/api/tags`.
pub fn parse_tags(body: &str) -> Result<Vec<Installed>, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("not JSON: {e}"))?;
    let list = v
        .get("models")
        .and_then(Value::as_array)
        .ok_or_else(|| "no model list in the answer".to_owned())?;
    Ok(list.iter().filter_map(installed_of).collect())
}

/// One model from an entry of the `models` list; `None` when the entry has no name.
fn installed_of(m: &Value) -> Option<Installed> {
    let name = m.get("name")?.as_str()?.to_owned();
    let details = m.get("details");
    let text = |key: &str| {
        details
            .and_then(|d| d.get(key))
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    Some(Installed {
        name,
        size_bytes: m.get("size").and_then(Value::as_u64),
        parameter_size: text("parameter_size"),
        quantization: text("quantization_level"),
    })
}
