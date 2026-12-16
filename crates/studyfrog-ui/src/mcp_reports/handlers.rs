//! The reads and tool calls of the reports: the resource and the two tools, each for the open vault.
use serde_json::{Value, json};
use studyfrog_agent::mcp_route::RESOURCE_NOT_FOUND;
use studyfrog_agent::mcp_types::{McpContent, McpError, McpResourceContent, mcp_error};
use studyfrog_service::reports::{ReportBundle, build_reports_local};

use super::sections::{forecast, report_json};
use super::{MAX_WORKLOAD_DAYS, REPORT_KINDS};
use crate::mcp_vault::{
    VaultCtx, arg_count, arg_str, internal, json_content, json_result, now_of, tool_error,
};

/// Build the reports of the open vault as of now, or the failure.
fn bundle(ctx: &VaultCtx) -> Result<ReportBundle, McpError> {
    let now = now_of(ctx);
    build_reports_local(&ctx.session, now).map_err(internal)
}

/// Read one report as a resource: the kind is the last part of the URI.
pub(super) fn read_report(
    ctx: &mut VaultCtx,
    uri: &str,
    parts: &[(String, String)],
) -> Result<McpResourceContent, McpError> {
    let kind = crate::mcp_vault::part(parts, "kind");
    if !REPORT_KINDS.contains(&kind) {
        let known = REPORT_KINDS.join(", ");
        return Err(mcp_error(
            RESOURCE_NOT_FOUND,
            format!("no report {kind}; there are {known}"),
        ));
    }
    let b = bundle(ctx)?;
    Ok(json_content(
        uri,
        &report_json(&b, kind).unwrap_or_default(),
    ))
}

/// The analytics tool: the report of the `kind` argument as JSON, or an error for an unknown kind.
pub(super) fn analytics(ctx: &mut VaultCtx, args: &Value) -> Result<McpContent, McpError> {
    let kind = arg_str(args, "kind").unwrap_or("retention");
    let b = bundle(ctx)?;
    match report_json(&b, kind) {
        Some(v) => Ok(json_result(&json!({"kind": kind, "report": v}))),
        None => Ok(tool_error(format!(
            "no report {kind}; there are {}",
            REPORT_KINDS.join(", ")
        ))),
    }
}

/// The workload tool: the forecast over the `days` argument, kept within the allowed range.
pub(super) fn workload(ctx: &mut VaultCtx, args: &Value) -> Result<McpContent, McpError> {
    let days = arg_count(args, "days", 30, (1, MAX_WORKLOAD_DAYS));
    let b = bundle(ctx)?;
    Ok(json_result(&forecast(&b, days)))
}
