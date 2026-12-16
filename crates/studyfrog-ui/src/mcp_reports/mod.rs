//! The reports of the MCP server (STORY-0118): `studyfrog://reports/{kind}` and the tools
//! `analytics_get_report` and `forecast_simulate_workload`, all computed by the same service as the
//! Reports screen. Read-only.

use studyfrog_agent::mcp_types::{
    McpRegistry, McpResourceTemplate, McpTool, register_resource, register_tool,
};

use crate::mcp_vault::{VaultCtx, read_only};

mod handlers;
mod sections;

use handlers::{analytics, read_report, workload};

/// The reports a client can ask for.
pub const REPORT_KINDS: [&str; 7] = [
    "retention",
    "forecast",
    "familiarity",
    "calibration",
    "runs",
    "latency",
    "leeches",
];

/// Days `forecast_simulate_workload` can cover.
pub const MAX_WORKLOAD_DAYS: usize = 365;

/// Register the reports resource and tools.
pub fn register(reg: McpRegistry<VaultCtx>) -> McpRegistry<VaultCtx> {
    let reg = register_resource(
        reg,
        McpResourceTemplate {
            uri_template: "studyfrog://reports/{kind}",
            name: "Report",
            description: "A report as JSON: retention (with true retention and the forgetting curves by stability), forecast (simulated reviews and study minutes), familiarity, calibration, runs, latency or leeches (with confusion pairs).",
            mime_type: "application/json",
            read: read_report,
        },
    );
    let reg = register_tool(
        reg,
        McpTool {
            name: "analytics_get_report",
            description: "Learning telemetry as JSON: retention by gap with true retention and forgetting curves by stability tier, answer latency, self-assessment calibration, familiarity, recent runs, the forecast, or leeches and confusion pairs.",
            input_schema: r#"{"type":"object","properties":{"kind":{"type":"string","enum":["retention","latency","calibration","familiarity","runs","forecast","leeches"],"default":"retention"}}}"#,
            annotations: read_only("Learning report"),
            staged: false,
            call: analytics,
        },
    );
    register_tool(
        reg,
        McpTool {
            name: "forecast_simulate_workload",
            description: "Simulated reviews and study minutes per day for the next days (at most 365) by stage with a P10-P90 band, the exam pacers, true retention and the backtest of the simpler forecast.",
            input_schema: r#"{"type":"object","properties":{"days":{"type":"integer","minimum":1,"maximum":365,"default":30}}}"#,
            annotations: read_only("Workload forecast"),
            staged: false,
            call: workload,
        },
    )
}
