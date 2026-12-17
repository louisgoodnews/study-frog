use super::*;

/// The fake server: this crate's `studyfrog-fake-mcp` program (tests/fixtures/fake_mcp.rs).
pub(super) const SERVER: &str = env!("CARGO_BIN_EXE_studyfrog-fake-mcp");

pub(super) fn fake(enabled: bool) -> McpServer {
    McpServer {
        name: "fake".into(),
        transport: McpTransport::Stdio {
            command: SERVER.into(),
            args: vec![],
        },
        enabled,
        trust_read_only: false,
        allowed: false,
    }
}

#[test]
pub(super) fn a_program_is_discovered_and_its_tools_are_called_over_its_standard_streams() {
    let found = discover_server(&fake(true), None).unwrap();
    assert_eq!(found.info, "fake 0.1");
    let tools: Vec<(&str, bool)> = found
        .tools
        .iter()
        .map(|t| (t.name.as_str(), t.read_only))
        .collect();
    assert_eq!(
        tools,
        [("lookup", true), ("save", false)],
        "no annotation counts as changing"
    );
    assert_eq!(
        found.resources,
        ["fake://library"],
        "the templates list failed and is empty"
    );
    assert_eq!(found.prompts, ["cite"]);
    let ran = call_server_tool(&fake(true), None, "save", &json!({"q": "x"})).unwrap();
    assert_eq!(ran, ("ran save".to_owned(), false));
    let off = discover_server(&fake(false), None).unwrap_err();
    assert!(off.contains("switched off"), "{off}");
}

#[test]
pub(super) fn a_session_skips_log_lines_reports_errors_and_times_out() {
    let mut link = stdio_open(SERVER, &[], Duration::from_secs(10)).unwrap();
    let err = stdio_request(&mut link, "nothing/here", &json!({})).unwrap_err();
    assert!(err.contains("no such method"), "{err}");
    let ok = stdio_request(&mut link, "prompts/list", &json!({})).unwrap();
    assert_eq!(
        ok["prompts"][0]["name"], "cite",
        "the log line before the error was skipped"
    );
    stdio_close(link);
    let mut silent = stdio_open(SERVER, &["silent".into()], Duration::from_millis(200)).unwrap();
    let late = stdio_request(&mut silent, "ping", &json!({})).unwrap_err();
    assert!(late.contains("in time"), "{late}");
    stdio_close(silent);
    assert!(stdio_open("/no/such/program", &[], Duration::from_secs(1)).is_err());
}

pub(super) fn shout(_: &mut (), args: &Value) -> Result<McpContent, McpError> {
    let text = args
        .get("text")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_uppercase();
    Ok(McpContent {
        text,
        is_error: false,
    })
}

#[test]
pub(super) fn studyfrogs_own_router_serves_as_an_in_process_server() {
    let tool = McpTool {
        name: "shout",
        description: "Upper case",
        input_schema: r#"{"type":"object"}"#,
        annotations: McpToolAnnotations {
            title: "Shout",
            read_only_hint: true,
            destructive_hint: false,
            idempotent_hint: true,
            open_world_hint: false,
        },
        staged: false,
        call: shout,
    };
    let reg = register_tool(registry_new("inner", "2.0"), tool);
    let mut id = 0;
    let mut ask = |method: &str, params: &Value| {
        id += 1;
        let message = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let answer = handle_message(&reg, &McpPolicy::default(), &mut (), &message).unwrap();
        studyfrog_agent::mcp_client::response_for(&answer, id).unwrap()
    };
    let init = ask("initialize", &json!({})).unwrap();
    let found = discover_with("inner", &mut ask, &init);
    assert_eq!(found.info, "inner 2.0");
    assert!(found.tools[0].read_only);
    let r = ask(
        "tools/call",
        &json!({"name": "shout", "arguments": {"text": "hi"}}),
    )
    .unwrap();
    assert_eq!(
        studyfrog_agent::mcp_client::call_text(&r),
        ("HI".to_owned(), false)
    );
}

pub(super) fn answer(
    status: u16,
    body: String,
    headers: Vec<(String, String)>,
) -> Result<HttpResponse, String> {
    Ok(HttpResponse {
        status,
        body,
        headers,
    })
}
