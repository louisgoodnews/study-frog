#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The assistant's MCP client as data: the servers file, consent and approval, and tool calls in a
//! conversation.

#[path = "mcp_client/tools.rs"]
mod tools;

use serde_json::json;
use studyfrog_agent::mcp_client::{
    McpServer, McpTransport, RemoteTool, needs_approval, server_refusal,
};
use studyfrog_agent::mcp_client_cfg::{parse_servers, render_servers, split_command};

fn server(name: &str, transport: McpTransport) -> McpServer {
    McpServer {
        name: name.into(),
        transport,
        enabled: true,
        trust_read_only: false,
        allowed: false,
    }
}

fn tool(name: &str, read_only: bool) -> RemoteTool {
    RemoteTool {
        name: name.into(),
        description: "d".into(),
        input_schema: json!({"type": "object"}),
        read_only,
        destructive: false,
    }
}

#[test]
fn the_servers_file_reads_back_and_bad_entries_are_refused() {
    let (cmd, args) = split_command(r#"npx -y "my server" --flag"#).unwrap();
    assert_eq!(
        (cmd.as_str(), args),
        (
            "npx",
            vec!["-y".to_owned(), "my server".into(), "--flag".into()]
        )
    );
    let mut zotero = server(
        "zotero",
        McpTransport::Stdio {
            command: cmd,
            args: vec!["a \"q\"".into()],
        },
    );
    zotero.trust_read_only = true;
    let web = server(
        "arxiv",
        McpTransport::Http {
            url: "https://x.org/mcp".into(),
        },
    );
    let list = vec![zotero, web];
    assert_eq!(parse_servers(&render_servers(&list)).unwrap(), list);
    for bad in [
        "[[server]]\nname = \"a\"\n",
        "[[server]]\nname = \"a\"\ncommand = \"x\"\nurl = \"http://y\"\n",
        "[[server]]\nname = \"a\"\nurl = \"ftp://y\"\n",
        "[[server]]\nname = \"a/b\"\ncommand = \"x\"\n",
        "[[server]]\nname = \"a\"\ncommand = \"x\"\n[[server]]\nname = \"A\"\ncommand = \"y\"\n",
    ] {
        assert!(parse_servers(bad).is_err(), "{bad}");
    }
    assert!(parse_servers("").unwrap().is_empty());
}

#[test]
fn only_trusted_read_only_tools_run_without_asking_and_remote_servers_need_consent() {
    let mut s = server(
        "z",
        McpTransport::Stdio {
            command: "z".into(),
            args: vec![],
        },
    );
    assert!(needs_approval(&s, &tool("find", true)), "not trusted yet");
    s.trust_read_only = true;
    assert!(!needs_approval(&s, &tool("find", true)));
    assert!(
        needs_approval(&s, &tool("save", false)),
        "changing tools always ask"
    );
    assert_eq!(server_refusal(&s), None);
    s.enabled = false;
    assert!(server_refusal(&s).unwrap().contains("switched off"));
    let mut remote = server(
        "r",
        McpTransport::Http {
            url: "https://r.org".into(),
        },
    );
    assert!(server_refusal(&remote).is_some());
    remote.allowed = true;
    assert_eq!(server_refusal(&remote), None);
    let local = server(
        "l",
        McpTransport::Http {
            url: "http://127.0.0.1:9/mcp".into(),
        },
    );
    assert_eq!(
        server_refusal(&local),
        None,
        "a local address needs no consent"
    );
}
