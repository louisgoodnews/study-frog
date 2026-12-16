//! The stack resource: a stack found by id, folder or title, with its familiarity and its items.

use serde_json::{Value, json};
use studyfrog_agent::mcp_route::RESOURCE_NOT_FOUND;
use studyfrog_agent::mcp_types::{McpError, McpResourceContent, mcp_error};
use studyfrog_md::ulid::{format_ulid, parse_ulid};
use studyfrog_store::overview::{StackRow, load_overview};

use crate::mcp_vault::{VaultCtx, internal, json_content, kind_word, now_of, part, rows_of};

/// `%2F` in an address part stands for `/`, so a nested folder fits in one part.
fn decoded(text: &str) -> String {
    text.replace("%2F", "/")
        .replace("%2f", "/")
        .replace("%20", " ")
}

/// The stack named by id, folder or (ignoring case) title.
pub(crate) fn find_stack<'a>(stacks: &'a [StackRow], wanted: &str) -> Option<&'a StackRow> {
    let wanted = decoded(wanted);
    let uid = parse_ulid(&wanted);
    stacks
        .iter()
        .find(|s| Some(s.uid) == uid || s.folder == wanted)
        .or_else(|| {
            stacks
                .iter()
                .find(|s| s.title.to_lowercase() == wanted.to_lowercase())
        })
}

/// Read the stack resource named in the address as JSON.
pub(super) fn read_stack(
    ctx: &mut VaultCtx,
    uri: &str,
    parts: &[(String, String)],
) -> Result<McpResourceContent, McpError> {
    let overview = load_overview(&ctx.session.conn).map_err(internal)?;
    let wanted = part(parts, "stack");
    let stack = find_stack(&overview.stacks, wanted)
        .ok_or_else(|| mcp_error(RESOURCE_NOT_FOUND, format!("no stack {wanted}")))?;
    let fam = studyfrog_service::fam_report::familiarity_report(&ctx.session.conn, now_of(ctx))
        .map_err(internal)?;
    let familiarity = fam
        .stacks
        .iter()
        .find(|g| g.folder == stack.folder)
        .and_then(|g| g.percent);
    let items: Vec<Value> = rows_of(ctx)?
        .iter()
        .filter(|i| i.row.stacks.contains(&stack.folder))
        .map(|i| json!({"id": format_ulid(i.uid), "key": i.row.key, "title": i.row.title, "kind": kind_word(i)}))
        .collect();
    let value = json!({
        "id": format_ulid(stack.uid), "key": stack.key, "title": stack.title,
        "folder": stack.folder, "parent": stack.parent, "subjects": stack.subjects,
        "scheduler": stack.scheduler.map(|s| format!("{s:?}").to_lowercase()),
        "daily_new_limit": stack.daily_new_limit, "daily_review_limit": stack.daily_review_limit,
        "familiarity_percent": familiarity, "items": items,
    });
    Ok(json_content(uri, &value))
}
