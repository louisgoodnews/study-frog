//! Reads a provider's answer: the model's text on success, or a sentence that says what went wrong.

use serde_json::Value;

use crate::provider::{HttpResponse, Protocol, Provider};

/// A short, safe excerpt of an error body (never the request, so a key cannot leak through it).
fn excerpt(body: &str) -> String {
    let text: String = body.chars().filter(|c| !c.is_control()).take(300).collect();
    if let Ok(v) = serde_json::from_str::<Value>(body) {
        let msg = v
            .pointer("/error/message")
            .or_else(|| v.get("error"))
            .and_then(Value::as_str);
        if let Some(m) = msg {
            return m.chars().take(300).collect();
        }
    }
    text
}

/// The text of the model's answer.
pub fn parse_reply(p: &Provider, r: &HttpResponse) -> Result<String, String> {
    if !(200..300).contains(&r.status) {
        let hint = match r.status {
            401 | 403 => " (the API key was refused)",
            404 => " (is the model name right, and is the server running?)",
            429 => " (too many requests; wait a moment)",
            _ => "",
        };
        return Err(format!(
            "{} answered {}{hint}: {}",
            p.name,
            r.status,
            excerpt(&r.body)
        ));
    }
    let v: Value = serde_json::from_str(&r.body)
        .map_err(|_| format!("{} sent something that is not JSON", p.name))?;
    let text = match p.protocol {
        Protocol::Ollama => v
            .pointer("/message/content")
            .and_then(Value::as_str)
            .map(str::to_owned),
        Protocol::Gemini => return gemini_text(p, &v),
        Protocol::OpenAiCompatible | Protocol::DeepSeek => v
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .map(str::to_owned),
        Protocol::Anthropic => v.get("content").and_then(Value::as_array).map(|parts| {
            parts
                .iter()
                .filter_map(|p| p.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("")
        }),
    };
    text.filter(|t| !t.trim().is_empty())
        .ok_or_else(|| format!("{} answered without any text", p.name))
}

/// The text of a Gemini answer. Without text it says why: a safety filter or another stop reason
/// (never the content of the request).
fn gemini_text(p: &Provider, v: &Value) -> Result<String, String> {
    let parts = v
        .pointer("/candidates/0/content/parts")
        .and_then(Value::as_array);
    let text: String = parts
        .map(|parts| {
            parts
                .iter()
                .filter_map(|part| part.get("text").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();
    if !text.trim().is_empty() {
        return Ok(text);
    }
    let stop = v
        .pointer("/candidates/0/finishReason")
        .or_else(|| v.pointer("/promptFeedback/blockReason"))
        .and_then(Value::as_str)
        .filter(|reason| *reason != "STOP");
    Err(match stop {
        Some(reason) => format!("{} gave no answer: it stopped with {reason}", p.name),
        None => format!("{} answered without any text", p.name),
    })
}
