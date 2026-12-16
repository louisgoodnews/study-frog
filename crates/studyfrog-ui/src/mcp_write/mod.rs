//! The authoring tools of the MCP server (STORY-0119): `vault_propose_items`,
//! `note_extract_inline_cards`, `diary_log_entry` and `calendar_plan_session`. They check their
//! input through the service and stage the changes for the user to review in the Assistant; only a
//! server started with `--mcp-allow-write` writes them directly.

mod common;
mod entries;
mod items;

use studyfrog_agent::mcp_types::{McpRegistry, McpTool, register_tool};

use crate::mcp_vault::VaultCtx;

pub use common::MAX_PROPOSED;
pub(crate) use common::{stacks, stage_or_apply};

use common::additive;
use entries::{diary, plan};
use items::propose;

/// Name, description, input schema, title and function of a tool.
type ToolRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    studyfrog_agent::mcp_types::McpToolFn<VaultCtx>,
);

/// Register the authoring tools.
pub fn register(mut reg: McpRegistry<VaultCtx>) -> McpRegistry<VaultCtx> {
    let tools: [ToolRow; 4] = [
        (
            "vault_propose_items",
            "Propose new cards, questions or notes, as a list of items or as StudyFrog CSV (stack,kind,front,back). They are checked and staged for the user to review; nothing is written until the user applies them (unless the server may write).",
            r#"{"type":"object","properties":{"items":{"type":"array","items":{"type":"object","properties":{"kind":{"type":"string","enum":["card","question","note"]},"stack":{"type":"string","description":"Stack folder, id or title"},"front":{"type":"string"},"back":{"type":"string"},"prompt":{"type":"string"},"reference":{"type":"string"},"title":{"type":"string"},"body":{"type":"string"}},"required":["kind","stack"]}},"csv":{"type":"string"},"summary":{"type":"string"}}}"#,
            "Propose items",
            propose,
        ),
        (
            "note_extract_inline_cards",
            "Turn the inline cards of a note (`Term :: Definition`, `Q:`/`A:` and `??:`/`A:` lines) into cards and questions in the note's stack, skipping ones that already exist. Staged for the user to review.",
            r#"{"type":"object","properties":{"note":{"type":"string","description":"The note's id or key"}},"required":["note"]}"#,
            "Extract inline cards",
            crate::mcp_extract::extract,
        ),
        (
            "diary_log_entry",
            "Record a learning diary reflection for a day with 1 to 5 self-assessment ratings (such as focus, understanding, confidence). Staged for the user to review.",
            r#"{"type":"object","properties":{"date":{"type":"string","description":"YYYY-MM-DD"},"title":{"type":"string"},"body":{"type":"string"},"study_minutes":{"type":"integer","minimum":0,"maximum":1440},"ratings":{"type":"object","additionalProperties":{"type":"integer","minimum":1,"maximum":5}},"stacks":{"type":"array","items":{"type":"string"}}},"required":["date"]}"#,
            "Log a diary entry",
            diary,
        ),
        (
            "calendar_plan_session",
            "Plan a study session (or an exam, task or appointment) on the vault's calendar on one day. Staged for the user to review.",
            r#"{"type":"object","properties":{"title":{"type":"string"},"date":{"type":"string","description":"YYYY-MM-DD"},"start":{"type":"string","description":"HH:MM local time"},"duration_minutes":{"type":"integer","minimum":1,"maximum":1440},"stack":{"type":"string","description":"Stack folder, id or title to rehearse"},"kind":{"type":"string","enum":["study","exam","task","appointment"],"default":"study"},"notes":{"type":"string"}},"required":["title","date","start","duration_minutes"]}"#,
            "Plan a session",
            plan,
        ),
    ];
    for (name, description, input_schema, title, call) in tools {
        reg = register_tool(
            reg,
            McpTool {
                name,
                description,
                input_schema,
                annotations: additive(title),
                staged: true,
                call,
            },
        );
    }
    reg
}
