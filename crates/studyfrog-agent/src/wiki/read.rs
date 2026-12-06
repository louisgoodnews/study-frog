//! Reads one proposed change from the model's JSON, and refuses what the checks do not allow.

use serde_json::Value;

use super::{Change, MAX_TEXT, PDF_PREFIX};

/// The field names an `update_item` change may write.
const FIELDS: [&str; 5] = ["body", "front", "back", "prompt", "reference"];

/// The trimmed text under `key`, or `None` when it is missing, blank or longer than [`MAX_TEXT`].
pub(crate) fn text_of(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.chars().count() <= MAX_TEXT)
        .map(str::to_owned)
}

/// The text under `key` when it is one line of at most 200 characters with no control characters.
pub(crate) fn line_of(v: &Value, key: &str) -> Option<String> {
    text_of(v, key).filter(|s| s.chars().count() <= 200 && !s.chars().any(char::is_control))
}

/// The `source` of a new item: only an id the model was shown, and only a PDF page.
fn source_of(v: &Value, uids: &[String]) -> Option<String> {
    text_of(v, "source").filter(|s| s.starts_with(PDF_PREFIX) && uids.contains(s))
}

/// Reads one change of the model's list. `uids` are the items the model was shown and `stacks`
/// the folders it may write to; an error names the action and what is wrong with it.
pub(crate) fn change_of(v: &Value, uids: &[String], stacks: &[String]) -> Result<Change, String> {
    let action = v.get("action").and_then(Value::as_str).unwrap_or("");
    let stack = || {
        text_of(v, "stack")
            .filter(|s| stacks.contains(s))
            .ok_or_else(|| format!("{action}: the stack is not one of the listed folders"))
    };
    let need = |k: &str, t: Option<String>| {
        t.ok_or_else(|| format!("{action}: \"{k}\" is missing or not usable"))
    };
    match action {
        "create_note" => Ok(Change::CreateNote {
            stack: stack()?,
            title: need("title", line_of(v, "title"))?,
            body: need("body", text_of(v, "body"))?,
        }),
        "create_card" => Ok(Change::CreateCard {
            stack: stack()?,
            front: need("front", text_of(v, "front"))?,
            back: need("back", text_of(v, "back"))?,
            source: source_of(v, uids),
        }),
        "create_question" => Ok(Change::CreateQuestion {
            stack: stack()?,
            prompt: need("prompt", text_of(v, "prompt"))?,
            reference: need("reference", text_of(v, "reference"))?,
            source: source_of(v, uids),
        }),
        "update_item" => {
            let uid = need("uid", text_of(v, "uid"))?;
            if !uids.contains(&uid) {
                return Err(format!(
                    "update_item: {uid} is not one of the items you were shown"
                ));
            }
            let fields: Vec<(String, String)> = v
                .get("fields")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter(|(k, _)| FIELDS.contains(&k.as_str()))
                .filter_map(|(k, t)| t.as_str().map(|t| (k.clone(), t.trim().to_owned())))
                .filter(|(_, t)| !t.is_empty() && t.chars().count() <= MAX_TEXT)
                .collect();
            if fields.is_empty() {
                return Err("update_item: no usable text to change".to_owned());
            }
            Ok(Change::UpdateItem { uid, fields })
        }
        "create_page" | "update_page" => crate::wiki_pages::page_change(action, v, uids),
        other => Err(format!("an unknown action \"{other}\"")),
    }
}
