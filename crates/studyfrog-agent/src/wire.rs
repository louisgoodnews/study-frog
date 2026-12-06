//! The requests and answers of the protocols.

use serde_json::{Value, json};

mod reply;

pub use reply::parse_reply;

use crate::provider::{HttpRequest, Message, Protocol, Provider, Role};

/// Seconds a model gets to answer (local models can be slow).
pub const TIMEOUT_SECS: u32 = 180;
/// Most tokens a reply may have (Anthropic needs it stated).
pub const MAX_TOKENS: u32 = 4096;

/// The word the OpenAI-style protocols use for a speaker.
fn role_word(r: Role) -> &'static str {
    match r {
        Role::User => "user",
        Role::Assistant => "assistant",
    }
}

/// The word Gemini uses for the assistant's turns.
fn gemini_role(r: Role) -> &'static str {
    match r {
        Role::User => "user",
        Role::Assistant => "model",
    }
}

/// The messages as the JSON turns the OpenAI-style protocols take.
fn turns(messages: &[Message]) -> Vec<Value> {
    messages
        .iter()
        .map(|m| json!({"role": role_word(m.role), "content": m.content}))
        .collect()
}

/// The address of `path` on the provider's base URL, without a doubled slash.
fn url(p: &Provider, path: &str) -> String {
    format!("{}{path}", p.base_url.trim_end_matches('/'))
}

/// The request that asks `p` to continue `messages` under the instructions in `system`. `key` is the
/// API key, when the provider needs one.
pub fn build_request(
    p: &Provider,
    key: Option<&str>,
    system: &str,
    messages: &[Message],
) -> Result<HttpRequest, String> {
    let json_header = ("Content-Type".to_owned(), "application/json".to_owned());
    let need_key = || {
        key.filter(|k| !k.is_empty())
            .ok_or_else(|| format!("\"{}\" needs an API key; add it first", p.name))
    };
    let (path, headers, body) = match p.protocol {
        Protocol::Ollama => {
            let mut all = vec![json!({"role": "system", "content": system})];
            all.extend(turns(messages));
            (
                "/api/chat",
                vec![json_header],
                json!({"model": p.model, "messages": all, "stream": false}),
            )
        }
        Protocol::OpenAiCompatible => {
            let mut all = vec![json!({"role": "system", "content": system})];
            all.extend(turns(messages));
            let auth = (
                "Authorization".to_owned(),
                format!(
                    "Bearer {}",
                    need_key().or_else(|e| if super::provider::is_local(p) {
                        Ok("")
                    } else {
                        Err(e)
                    })?
                ),
            );
            (
                "/v1/chat/completions",
                vec![json_header, auth],
                json!({"model": p.model, "messages": all}),
            )
        }
        Protocol::DeepSeek => {
            let mut all = vec![json!({"role": "system", "content": system})];
            all.extend(turns(messages));
            let auth = (
                "Authorization".to_owned(),
                format!("Bearer {}", need_key()?),
            );
            (
                "/chat/completions",
                vec![json_header, auth],
                json!({"model": p.model, "messages": all}),
            )
        }
        Protocol::Gemini => {
            // The key goes in a header, never in the address, so it cannot end up in a URL log.
            let headers = vec![
                json_header,
                ("x-goog-api-key".to_owned(), need_key()?.to_owned()),
            ];
            let contents: Vec<Value> = messages
                .iter()
                .map(|m| json!({"role": gemini_role(m.role), "parts": [{"text": m.content}]}))
                .collect();
            let path = format!("/v1beta/models/{}:generateContent", p.model);
            return Ok(HttpRequest {
                url: url(p, &path),
                headers,
                body: json!({
                    "system_instruction": {"parts": [{"text": system}]},
                    "contents": contents,
                    "generationConfig": {"maxOutputTokens": MAX_TOKENS},
                })
                .to_string(),
                timeout_secs: TIMEOUT_SECS,
            });
        }
        Protocol::Anthropic => {
            let headers = vec![
                json_header,
                ("x-api-key".to_owned(), need_key()?.to_owned()),
                ("anthropic-version".to_owned(), "2023-06-01".to_owned()),
            ];
            (
                "/v1/messages",
                headers,
                json!({"model": p.model, "max_tokens": MAX_TOKENS, "system": system, "messages": turns(messages)}),
            )
        }
    };
    Ok(HttpRequest {
        url: url(p, path),
        headers,
        body: body.to_string(),
        timeout_secs: TIMEOUT_SECS,
    })
}
