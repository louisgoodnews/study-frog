//! Opening a session with an MCP server and the calls the app makes on it: discovery, and one tool call.

use std::time::Duration;

use serde_json::{Value, json};
use studyfrog_agent::mcp_client::{
    Discovered, McpServer, McpTransport, call_text, client_notification, info_of,
    initialize_params, names_of, server_refusal, tools_of,
};
use studyfrog_agent::provider::Transport;

use super::http::{http_post, http_request};
use super::stdio::{send_line, stdio_close, stdio_open, stdio_request};

/// How long one answer may take.
pub const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);

/// Ask a server: `method` with `params`, the result or why not.
pub type Ask<'a> = dyn FnMut(&str, &Value) -> Result<Value, String> + 'a;

/// Discover what a server offers through `ask` (after `initialize`). Lists a server does not
/// support are left empty.
pub fn discover_with(name: &str, ask: &mut Ask<'_>, init: &Value) -> Discovered {
    let mut list = |method: &str| ask(method, &json!({})).unwrap_or(Value::Null);
    let tools = tools_of(&list("tools/list"));
    let mut resources = names_of(&list("resources/list"), "resources", "uri");
    resources.extend(names_of(
        &list("resources/templates/list"),
        "resourceTemplates",
        "uriTemplate",
    ));
    let prompts = names_of(&list("prompts/list"), "prompts", "name");
    Discovered {
        server: name.to_owned(),
        info: info_of(init),
        tools,
        resources,
        prompts,
    }
}

/// Open a session with the server, run `work` in it, and close it.
fn with_session<T>(
    server: &McpServer,
    transport: Option<Transport>,
    work: impl FnOnce(&mut Ask<'_>, &Value) -> T,
) -> Result<T, String> {
    if let Some(why) = server_refusal(server) {
        return Err(why);
    }
    let init = initialize_params(env!("CARGO_PKG_VERSION"));
    match &server.transport {
        McpTransport::Stdio { command, args } => {
            let mut link = stdio_open(command, args, ANSWER_TIMEOUT)?;
            let started = stdio_request(&mut link, "initialize", &init);
            let out = started.and_then(|answer| {
                send_line(&mut link, &client_notification("notifications/initialized"))?;
                let mut ask = |m: &str, p: &Value| stdio_request(&mut link, m, p);
                Ok(work(&mut ask, &answer))
            });
            stdio_close(link);
            out
        }
        McpTransport::Http { url } => {
            let transport = transport.ok_or("This build cannot reach the network.")?;
            let (answer, session) = http_request(transport, (url, None), (1, "initialize", &init))?;
            let session = session.as_deref();
            let note = client_notification("notifications/initialized");
            let _ = http_post(transport, url, session, note);
            let mut id = 1;
            let mut ask = |m: &str, p: &Value| {
                id += 1;
                http_request(transport, (url, session), (id, m, p)).map(|(v, _)| v)
            };
            Ok(work(&mut ask, &answer))
        }
    }
}

/// What a server offers.
pub fn discover_server(
    server: &McpServer,
    transport: Option<Transport>,
) -> Result<Discovered, String> {
    with_session(server, transport, |ask, init| {
        discover_with(&server.name, ask, init)
    })
}

/// Call a tool of a server: its text and whether it is an error.
pub fn call_server_tool(
    server: &McpServer,
    transport: Option<Transport>,
    tool: &str,
    arguments: &Value,
) -> Result<(String, bool), String> {
    let params = json!({"name": tool, "arguments": arguments});
    with_session(server, transport, |ask, _| {
        ask("tools/call", &params).map(|r| call_text(&r))
    })?
}
