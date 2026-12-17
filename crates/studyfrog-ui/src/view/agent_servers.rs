//! The assistant's external tool servers on the Connections tab (STORY-0121): each registered
//! server with its switches and what it offers, and the form for a new one.
mod rest;
pub use rest::*;

use eframe::egui::{self, RichText};
use studyfrog_agent::mcp_client::{Discovered, McpServer, McpTransport, server_is_local};
use studyfrog_agent::provider::host_of;

use crate::agent_mcp_types::McpMsg;
use crate::agent_types::AgentMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;
use crate::view::widgets::text_field;

/// Pushes an MCP server message onto the output.
fn send(out: &mut Vec<Msg>, m: McpMsg) {
    out.push(Msg::Agent(AgentMsg::Mcp(m)));
}

/// Returns where an MCP server runs: the command it starts or the address it connects to.
fn where_it_is(s: &McpServer) -> String {
    match &s.transport {
        McpTransport::Stdio { command, args } => format!("runs {command} {}", args.join(" ")),
        McpTransport::Http { url } => url.clone(),
    }
}

/// Draws the servers that discovery found and offers to add them.
fn offered(d: &Discovered, ui: &mut egui::Ui) {
    let weak = palette_of(ui).text_weak;
    ui.label(
        RichText::new(format!(
            "{}: {} tools, {} resources, {} prompts",
            d.info,
            d.tools.len(),
            d.resources.len(),
            d.prompts.len()
        ))
        .color(weak),
    );
    for t in &d.tools {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&t.name).strong());
            let badge = match (t.read_only, t.destructive) {
                (true, _) => "read-only",
                (false, true) => "may delete",
                (false, false) => "changes things",
            };
            kit::pill(ui, badge, weak);
            ui.label(RichText::new(&t.description).color(weak));
        });
    }
    for r in &d.resources {
        ui.label(RichText::new(format!("Resource: {r}")).color(weak));
    }
    for p in &d.prompts {
        ui.label(RichText::new(format!("Prompt: {p}")).color(weak));
    }
}
