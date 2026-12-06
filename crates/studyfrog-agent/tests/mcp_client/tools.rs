//! Tool offers and tool calls in a conversation: what the model is told, and how a call is read back.

use serde_json::json;
use studyfrog_agent::mcp_client::{Discovered, McpTransport};
use studyfrog_agent::mcp_client_chat::{parse_tool_call, result_message, tools_block};

use super::{server, tool};

#[test]
fn usable_tools_go_into_the_instructions_and_a_call_is_read_back() {
    let s = server(
        "zotero",
        McpTransport::Stdio {
            command: "z".into(),
            args: vec![],
        },
    );
    let mut off = server(
        "off",
        McpTransport::Stdio {
            command: "o".into(),
            args: vec![],
        },
    );
    off.enabled = false;
    let found = vec![
        Discovered {
            server: "zotero".into(),
            tools: vec![tool("lookup", true)],
            ..Discovered::default()
        },
        Discovered {
            server: "off".into(),
            tools: vec![tool("hidden", true)],
            ..Discovered::default()
        },
    ];
    let block = tools_block(&[s.clone(), off], &found);
    assert!(block.contains("\"tool_call\"") && block.contains("lookup"));
    assert!(
        !block.contains("hidden"),
        "a switched-off server's tools are not offered"
    );
    assert_eq!(tools_block(&[s], &[]), "");
    let call = parse_tool_call("Sure.\n```json\n{\"tool_call\": {\"server\": \"zotero\", \"tool\": \"lookup\", \"arguments\": {\"q\": \"cells\"}}}\n```").unwrap();
    assert_eq!(
        (call.server.as_str(), call.tool.as_str()),
        ("zotero", "lookup")
    );
    assert_eq!(call.arguments, json!({"q": "cells"}));
    assert_eq!(
        parse_tool_call("{\"summary\": \"x\", \"changes\": []}"),
        None
    );
    assert_eq!(
        parse_tool_call("{\"tool_call\": {\"server\": \"z\", \"tool\": \"t\", \"arguments\": 3}}"),
        None
    );
    let done = result_message(&call, &Ok(("2 papers".into(), false)));
    assert!(done.contains("Tool lookup on zotero (result):\n2 papers"));
    let refused = result_message(&call, &Err("the user did not allow this call".into()));
    assert!(refused.contains("(not run)"));
}
