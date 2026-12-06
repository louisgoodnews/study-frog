//! Reading the text, reasoning and errors out of one JSON chunk of a model server.

/// Extracts a token string from a llama-server or OpenAI-compatible JSON chunk.
pub fn extract_llama_token(json_str: &str) -> Option<String> {
    let val: serde_json::Value = serde_json::from_str(json_str).ok()?;

    // 1. llama-server native /completion format: {"content": "..."}
    if let Some(c) = val.get("content").and_then(|v| v.as_str()) {
        return Some(c.to_string());
    }

    // 2. OpenAI /v1/chat/completions format: choices[0].delta.content
    if let Some(c) = val
        .get("choices")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .and_then(|first| first.get("delta"))
        .and_then(|delta| delta.get("content"))
        .and_then(|v| v.as_str())
    {
        return Some(c.to_string());
    }

    // 3. OpenAI legacy text format: choices[0].text
    if let Some(t) = val
        .get("choices")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .and_then(|first| first.get("text"))
        .and_then(|v| v.as_str())
    {
        return Some(t.to_string());
    }

    // 4. Generic token field fallback: {"token": "..."}
    if let Some(t) = val.get("token").and_then(|v| v.as_str()) {
        return Some(t.to_string());
    }

    None
}

/// The reasoning text of a chunk, if it carries any.
pub(super) fn extract_thinking(val: &serde_json::Value) -> Option<String> {
    if let Some(t) = val.get("thinking").and_then(|v| v.as_str()) {
        return Some(t.to_string());
    }
    val.get("choices")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .and_then(|first| first.get("delta"))
        .and_then(|delta| {
            delta
                .get("reasoning_content")
                .or_else(|| delta.get("thinking"))
        })
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

/// The error message of a chunk, if it carries one.
pub(super) fn extract_error(val: &serde_json::Value) -> Option<String> {
    let err = val.get("error")?;
    if let Some(msg) = err.get("message").and_then(|m| m.as_str()) {
        return Some(msg.to_string());
    }
    if let Some(s) = err.as_str() {
        return Some(s.to_string());
    }
    Some(err.to_string())
}
