//! The vault summary resource: the vault's name, its stacks, items by kind, due and new counts
//! and the streak.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use studyfrog_agent::mcp_types::{McpError, McpResourceContent};
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::home::home_summary;
use studyfrog_service::timezone::{local_day_window, local_offset_minutes};
use studyfrog_store::overview::load_overview;

use crate::mcp_vault::{VaultCtx, internal, json_content, kind_word, now_of, rows_of};

/// Read the vault summary resource as JSON.
pub(super) fn read_summary(
    ctx: &mut VaultCtx,
    uri: &str,
    _: &[(String, String)],
) -> Result<McpResourceContent, McpError> {
    let overview = load_overview(&ctx.session.conn).map_err(internal)?;
    let now = now_of(ctx);
    let home = home_summary(
        &ctx.session,
        now,
        local_offset_minutes(now),
        local_day_window(now),
    )
    .map_err(internal)?;
    let stacks: Vec<Value> = overview
        .stacks
        .iter()
        .map(|s| {
            let due = home.stacks.iter().find(|d| d.uid == s.uid);
            json!({
                "id": format_ulid(s.uid), "title": s.title, "folder": s.folder,
                "parent": s.parent, "notes": s.notes, "cards": s.cards, "questions": s.questions,
                "due": due.map_or(0, |d| d.due), "new": due.map_or(0, |d| d.new),
            })
        })
        .collect();
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    for item in rows_of(ctx)? {
        *by_kind.entry(kind_word(&item)).or_default() += 1;
    }
    let name = ctx
        .session
        .root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned());
    let summary = json!({
        "vault": name, "stacks": stacks, "items_outside_stacks": overview.inbox_items,
        "items_by_kind": by_kind, "due_now": home.due_now, "new_items": home.new_items,
        "reviews_today": home.reviews_today, "streak_days": home.streak_days,
    });
    Ok(json_content(uri, &summary))
}
