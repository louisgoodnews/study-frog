//! The assistant's external tool servers (STORY-0121): registering them, switching them, and asking
//! what they offer. Tool calls are in [`crate::mcp_tool_calls`]. Pure: each step takes the state
//! and gives it back changed (edited in place, since the state is large and copies of it fill the
//! stack).

use studyfrog_agent::mcp_client::{McpServer, McpTransport};
use studyfrog_agent::mcp_client_cfg::{server_problem, split_command};

use crate::agent_mcp_types::{AgentEffect, McpMsg};
use crate::agent_ui::fail_in_place;
use crate::effect::Effect;
use crate::state::State;

/// Builds the effect that saves the given list of MCP servers.
fn save(servers: Vec<McpServer>) -> Vec<Effect> {
    vec![Effect::Agent(AgentEffect::SaveServers(servers))]
}

/// The servers with one of them changed.
fn changed(state: &mut State, name: &str, f: impl Fn(&mut McpServer)) -> Vec<Effect> {
    let mut list = state.agent.mcp.servers.clone();
    list.iter_mut().filter(|s| s.name == name).for_each(f);
    save(list)
}

/// Reads a line as an HTTP address when it starts with http, otherwise as a command with its arguments.
fn transport_of(line: &str) -> Option<McpTransport> {
    if line.starts_with("http://") || line.starts_with("https://") {
        return Some(McpTransport::Http {
            url: line.to_owned(),
        });
    }
    split_command(line).map(|(command, args)| McpTransport::Stdio { command, args })
}

/// Builds a new server from the form, checks it against the list, and returns the effect that saves the extended list.
fn add_server(state: &mut State) -> Vec<Effect> {
    let form = std::mem::take(&mut state.agent.mcp.form);
    let Some(transport) = transport_of(form.line.trim()) else {
        state.agent.mcp.form = form;
        return fail_in_place(
            state,
            "Give the program to start or the address.".to_owned(),
        );
    };
    let server = McpServer {
        name: form.name.trim().to_owned(),
        transport,
        enabled: true,
        trust_read_only: false,
        allowed: false,
    };
    if let Some(why) = server_problem(&server, &state.agent.mcp.servers) {
        state.agent.mcp.form = form;
        return fail_in_place(state, why);
    }
    let mut list = state.agent.mcp.servers.clone();
    list.push(server);
    save(list)
}

/// True for the messages about tool servers and tool calls (the others are about staging).
pub fn handles(msg: &McpMsg) -> bool {
    !matches!(
        msg,
        McpMsg::Loaded(_)
            | McpMsg::Review(_)
            | McpMsg::Discard(_)
            | McpMsg::Undo(_)
            | McpMsg::Undone(_)
    )
}

/// Starts discovering the tools of the named server and marks the assistant busy, or does nothing when no server has that name.
fn discover(state: &mut State, name: &str) -> Vec<Effect> {
    let Some(s) = state
        .agent
        .mcp
        .servers
        .iter()
        .find(|s| s.name == name)
        .cloned()
    else {
        return Vec::new();
    };
    state.agent.busy = true;
    state.agent.error = None;
    vec![Effect::Agent(AgentEffect::Discover(s))]
}

/// Stores the discovery result for its server, replacing any earlier result, and clears the busy flag.
fn discovered(state: &mut State, d: studyfrog_agent::mcp_client::Discovered) {
    state.agent.busy = false;
    let found = &mut state.agent.mcp.found;
    found.retain(|f| f.server != d.server);
    found.push(d);
}

/// Handle the tool-server messages of the assistant (see [`handles`]). The tool-call messages go to their
/// module; the rest are applied by [`apply`].
pub fn update(state: &mut State, msg: McpMsg) -> Vec<Effect> {
    match msg {
        McpMsg::Servers(_)
        | McpMsg::Discovered(_)
        | McpMsg::FormName(_)
        | McpMsg::FormLine(_)
        | McpMsg::AddServer
        | McpMsg::RemoveServer(_)
        | McpMsg::Enable(..)
        | McpMsg::Trust(..)
        | McpMsg::Allow(..)
        | McpMsg::Discover(_) => apply(state, msg),
        other => crate::mcp_tool_calls::update(state, other),
    }
}

/// Applies a tool-server message to the state and returns its effects.
fn apply(state: &mut State, msg: McpMsg) -> Vec<Effect> {
    match msg {
        McpMsg::Servers(Err(e)) | McpMsg::Discovered(Err(e)) => fail_in_place(state, e),
        McpMsg::Servers(Ok(servers)) => {
            state.agent.mcp.servers = servers;
            Vec::new()
        }
        McpMsg::FormName(name) => {
            state.agent.mcp.form.name = name;
            Vec::new()
        }
        McpMsg::FormLine(line) => {
            state.agent.mcp.form.line = line;
            Vec::new()
        }
        McpMsg::AddServer => add_server(state),
        McpMsg::RemoveServer(name) => {
            let mut list = state.agent.mcp.servers.clone();
            list.retain(|s| s.name != name);
            save(list)
        }
        McpMsg::Enable(n, on) => changed(state, &n, |s| s.enabled = on),
        McpMsg::Trust(n, on) => changed(state, &n, |s| s.trust_read_only = on),
        McpMsg::Allow(n, on) => changed(state, &n, |s| s.allowed = on),
        McpMsg::Discover(name) => discover(state, &name),
        McpMsg::Discovered(Ok(d)) => {
            discovered(state, d);
            Vec::new()
        }
        _ => Vec::new(), // routed by update
    }
}
