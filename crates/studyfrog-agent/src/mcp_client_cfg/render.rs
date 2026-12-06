//! Writes the servers back out as `mcp_servers.toml` text.

use crate::mcp_client::{McpServer, McpTransport};

/// One string as a quoted TOML value.
fn quoted(s: &str) -> String {
    toml::Value::String(s.to_owned()).to_string()
}

/// The text of `mcp_servers.toml`.
pub fn render_servers(list: &[McpServer]) -> String {
    let mut out = String::from("# External MCP tool servers the StudyFrog assistant may use.\n");
    for s in list {
        out.push_str(&format!("\n[[server]]\nname = {}\n", quoted(&s.name)));
        match &s.transport {
            McpTransport::Stdio { command, args } => {
                let args: Vec<String> = args.iter().map(|a| quoted(a)).collect();
                out.push_str(&format!(
                    "command = {}\nargs = [{}]\n",
                    quoted(command),
                    args.join(", ")
                ));
            }
            McpTransport::Http { url } => out.push_str(&format!("url = {}\n", quoted(url))),
        }
        out.push_str(&format!(
            "enabled = {}\ntrust_read_only = {}\nallowed = {}\n",
            s.enabled, s.trust_read_only, s.allowed
        ));
    }
    out
}
