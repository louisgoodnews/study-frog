//! The diary and session-planning tools, `diary_log_entry` and `calendar_plan_session`: each turns
//! one call's arguments into one staged change.

use serde_json::Value;
use studyfrog_agent::mcp_stage::{diary_change_of, session_change_of};
use studyfrog_agent::mcp_types::{McpContent, McpError};

use super::common::{stacks, stage_or_apply};
use super::items::folder_of;
use crate::mcp_vault::{VaultCtx, tool_error};

/// Run `diary_log_entry`: stage one diary entry.
pub(super) fn diary(ctx: &mut VaultCtx, args: &Value) -> Result<McpContent, McpError> {
    match diary_change_of(args) {
        Ok(c) => stage_or_apply(ctx, ("diary_log_entry", "A diary entry"), vec![c], &[]),
        Err(why) => Ok(tool_error(why)),
    }
}

/// Run `calendar_plan_session`: stage one planned session.
pub(super) fn plan(ctx: &mut VaultCtx, args: &Value) -> Result<McpContent, McpError> {
    let all = stacks(ctx)?;
    let folders: Vec<String> = all.iter().map(|s| s.folder.clone()).collect();
    match session_change_of(&folder_of(&all, args), &folders) {
        Ok(c) => stage_or_apply(
            ctx,
            ("calendar_plan_session", "A planned session"),
            vec![c],
            &[],
        ),
        Err(why) => Ok(tool_error(why)),
    }
}
