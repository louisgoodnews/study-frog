//! The batch proposal tool `vault_propose_items`: it reads a list of items or a StudyFrog CSV,
//! turns each item into a change and stages them.

use serde_json::{Value, json};
use studyfrog_agent::mcp_stage::proposed_change;
use studyfrog_agent::mcp_types::{McpContent, McpError};
use studyfrog_store::overview::StackRow;

use super::common::{MAX_PROPOSED, stacks, stage_or_apply};
use crate::mcp_vault::{VaultCtx, arg_str, tool_error};
use crate::mcp_vault_read::find_stack;

/// The folder of a stack named by folder, id or title, as the change needs it.
pub(super) fn folder_of(all: &[StackRow], v: &Value) -> Value {
    let mut v = v.clone();
    let named = v.get("stack").and_then(Value::as_str).map(str::to_owned);
    if let (Some(s), Some(obj)) = (named.and_then(|n| find_stack(all, &n)), v.as_object_mut()) {
        obj.insert("stack".to_owned(), json!(s.folder));
    }
    v
}

/// An item of the batch as the action object of a change, with `\n` written out as new lines.
fn item_action(v: &Value) -> Value {
    let un = |k: &str| {
        let text = v.get(k).and_then(Value::as_str).unwrap_or("");
        json!(studyfrog_service::content::unescape_newlines(text))
    };
    let kind = v.get("kind").and_then(Value::as_str).unwrap_or("card");
    match kind {
        "note" => {
            json!({"action": "create_note", "stack": v["stack"], "title": un("title"), "body": un("body")})
        }
        "question" => {
            json!({"action": "create_question", "stack": v["stack"], "prompt": un("prompt"), "reference": un("reference")})
        }
        _ => {
            json!({"action": "create_card", "stack": v["stack"], "front": un("front"), "back": un("back")})
        }
    }
}

/// The items of a StudyFrog CSV (`stack,kind,...`) as batch items.
fn csv_items(text: &str) -> Result<Vec<Value>, String> {
    let bundle = studyfrog_service::xfer_csv::from_csv(text)?;
    Ok(bundle
        .items
        .iter()
        .map(|i| {
            let kind = format!("{:?}", i.kind).to_lowercase();
            json!({"kind": kind, "stack": i.stack, "title": i.title, "front": i.text, "back": i.answer,
                "prompt": i.text, "reference": i.answer, "body": i.text})
        })
        .collect())
}

/// Run `vault_propose_items`: check each proposed item and stage the valid ones.
pub(super) fn propose(ctx: &mut VaultCtx, args: &Value) -> Result<McpContent, McpError> {
    let all = stacks(ctx)?;
    let folders: Vec<String> = all.iter().map(|s| s.folder.clone()).collect();
    let mut items: Vec<Value> = args
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if let Some(text) = arg_str(args, "csv") {
        match csv_items(text) {
            Ok(more) => items.extend(more),
            Err(e) => return Ok(tool_error(format!("the CSV cannot be read: {e}"))),
        }
    }
    let mut rejected = Vec::new();
    if items.len() > MAX_PROPOSED {
        rejected.push(format!("Only the first {MAX_PROPOSED} items are kept."));
        items.truncate(MAX_PROPOSED);
    }
    let mut changes = Vec::new();
    for (i, item) in items.iter().enumerate() {
        match proposed_change(&item_action(&folder_of(&all, item)), &folders) {
            Ok(c) => changes.push(c),
            Err(why) => rejected.push(format!("Item {}: {why}", i + 1)),
        }
    }
    let summary = arg_str(args, "summary").unwrap_or("Items proposed by an AI client");
    stage_or_apply(ctx, ("vault_propose_items", summary), changes, &rejected)
}
