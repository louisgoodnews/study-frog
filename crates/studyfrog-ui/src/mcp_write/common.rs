//! Shared parts of the authoring tools: the proposal limit, the annotations, the stack list and
//! the step that stages or applies a change set.

use serde_json::json;
use studyfrog_agent::mcp_types::{McpContent, McpError, McpToolAnnotations};
use studyfrog_agent::wiki::Change;
use studyfrog_service::agent_vault::apply_changes;
use studyfrog_service::create::fresh_id_source;
use studyfrog_service::mcp_staging::stage_changes;
use studyfrog_store::overview::{StackRow, load_overview};

use crate::mcp_vault::{VaultCtx, internal, json_result, now_of, tool_error};

/// Most changes one call may propose.
pub const MAX_PROPOSED: usize = 200;

/// The annotations of a tool that adds to the vault and never overwrites.
pub(crate) const fn additive(title: &'static str) -> McpToolAnnotations {
    McpToolAnnotations {
        title,
        read_only_hint: false,
        destructive_hint: false,
        idempotent_hint: false,
        open_world_hint: false,
    }
}

/// The stacks of the vault, as the service lists them.
pub(crate) fn stacks(ctx: &VaultCtx) -> Result<Vec<StackRow>, McpError> {
    Ok(load_overview(&ctx.session.conn).map_err(internal)?.stacks)
}

/// Stage the changes (or, when the server may write, apply them) and say what happened.
pub(crate) fn stage_or_apply(
    ctx: &mut VaultCtx,
    (tool, summary): (&str, &str),
    changes: Vec<Change>,
    rejected: &[String],
) -> Result<McpContent, McpError> {
    if changes.is_empty() {
        return Ok(tool_error(format!(
            "Nothing usable was proposed. {}",
            rejected.join(" ")
        )));
    }
    let now = now_of(ctx);
    let ids = fresh_id_source(u64::try_from(now.0).unwrap_or(0)).map_err(internal)?;
    if ctx.policy.allow_write {
        let done = apply_changes(&mut ctx.session, &changes, ids, now);
        return Ok(json_result(&json!({
            "applied": {"created": done.created, "updated": done.updated, "failed": done.failed},
            "rejected": rejected,
        })));
    }
    let id = stage_changes(&ctx.session.root, (tool, summary), changes.clone(), ids)
        .map_err(internal)?;
    Ok(json_result(&json!({
        "staged": id, "changes": changes.len(), "rejected": rejected,
        "note": "Nothing was written. The user reviews and applies this in StudyFrog: Assistant > Work the vault > Proposals from AI tools.",
    })))
}
