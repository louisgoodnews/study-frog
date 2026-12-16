//! The item resource: an item found by id or key, its Markdown file and its schedules as JSON.

use std::fs;

use serde_json::{Value, json};
use studyfrog_agent::mcp_route::RESOURCE_NOT_FOUND;
use studyfrog_agent::mcp_types::{McpError, McpResourceContent, mcp_error};
use studyfrog_md::ulid::{format_ulid, parse_ulid};
use studyfrog_service::item_schedule::{ItemSchedule, ScheduleState, item_schedules};
use studyfrog_service::library_rows::LibraryItem;

use crate::mcp_vault::{VaultCtx, internal, invalid, json_content, part, rows_of};

/// The item named by its id or its key (`FLASHCARD_12`, ignoring case).
pub(crate) fn find_item<'a>(items: &'a [LibraryItem], wanted: &str) -> Option<&'a LibraryItem> {
    let uid = parse_ulid(wanted);
    items.iter().find(|i| {
        Some(i.uid) == uid
            || i.row
                .key
                .as_deref()
                .is_some_and(|k| k.eq_ignore_ascii_case(wanted))
    })
}

/// One schedule as JSON: its stack, folder, due and last review times, and its FSRS or SM-2 state.
fn schedule_json(s: &ItemSchedule) -> Value {
    let state = match s.state {
        ScheduleState::Fsrs {
            stability,
            difficulty,
        } => json!({"algorithm": "fsrs", "stability_days": stability, "difficulty": difficulty}),
        ScheduleState::Sm2 {
            ease,
            repetitions,
            interval_days,
        } => {
            json!({"algorithm": "sm2", "ease": ease, "repetitions": repetitions, "interval_days": interval_days})
        }
    };
    json!({
        "stack": format_ulid(s.stack), "folder": s.folder, "due_ms": s.due_ms,
        "last_review_ms": s.last_review_ms, "state": state,
    })
}

/// Read the item resource: its Markdown file, with its schedules as a second resource.
pub(super) fn read_item(
    ctx: &mut VaultCtx,
    uri: &str,
    parts: &[(String, String)],
) -> Result<McpResourceContent, McpError> {
    let wanted = part(parts, "id");
    let items = rows_of(ctx)?;
    let item = find_item(&items, wanted)
        .ok_or_else(|| mcp_error(RESOURCE_NOT_FOUND, format!("no item {wanted}")))?;
    let root = &ctx.session.root;
    let full = root.join(&item.row.path);
    let inside =
        matches!((full.canonicalize(), root.canonicalize()), (Ok(f), Ok(b)) if f.starts_with(&b));
    if !inside {
        return Err(invalid("the item's file is not inside the vault"));
    }
    let text = fs::read_to_string(&full).map_err(internal)?;
    let schedules = item_schedules(&ctx.session.conn, item.uid).map_err(internal)?;
    let schedule = json!({
        "id": format_ulid(item.uid), "key": item.row.key, "path": item.row.path,
        "schedules": schedules.iter().map(schedule_json).collect::<Vec<_>>(),
    });
    Ok(McpResourceContent {
        uri: uri.to_owned(),
        mime_type: "text/markdown",
        text,
        more: vec![json_content(&format!("{uri}#schedule"), &schedule)],
    })
}
