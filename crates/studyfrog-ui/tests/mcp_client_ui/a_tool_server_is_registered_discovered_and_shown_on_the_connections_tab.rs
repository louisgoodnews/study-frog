use super::*;

#[test]
pub(super) fn a_tool_server_is_registered_discovered_and_shown_on_the_connections_tab() {
    let (mut model, mut worker, _vault) = ready("mcp-client-tab");
    assert_eq!(model.state.agent.mcp.servers.len(), 1);
    assert_eq!(model.state.agent.mcp.found[0].tools.len(), 2);
    send(&mut model, &mut worker, mcp(McpMsg::FormName("web".into())));
    send(
        &mut model,
        &mut worker,
        mcp(McpMsg::FormLine("https://tools.example.org/mcp".into())),
    );
    send(&mut model, &mut worker, mcp(McpMsg::AddServer));
    let saved =
        std::fs::read_to_string(worker.config_dir.clone().unwrap().join("mcp_servers.toml"))
            .unwrap();
    assert!(saved.contains("name = \"web\"") && saved.contains("trust_read_only = false"));
    send(
        &mut model,
        &mut worker,
        Msg::Agent(AgentMsg::Tab(AgentTab::Connections)),
    );
    let mut h = common::views::harness(model);
    h.run_steps(2);
    for text in [
        "Tool servers (MCP)",
        "Use fake",
        "Run read-only tools of fake without asking",
        "Discover fake",
        "lookup",
        "read-only",
        "changes things",
        "Resource: fake://library",
        "Prompt: cite",
        "Allow sending text to tools.example.org",
        "Add tool server",
    ] {
        assert!(h.query_all_by_label(text).count() >= 1, "missing {text}");
    }
    h.get_by_label("Run read-only tools of fake without asking")
        .click_accesskit();
    h.run_steps(2);
    let (mut model, effects) = std::mem::take(h.state_mut());
    run_to_idle(&mut model, &mut worker, effects);
    assert!(
        model.state.agent.mcp.servers[0].trust_read_only,
        "saved and read back"
    );
}

pub(super) fn last_request() -> String {
    ASKED.lock().unwrap().last().cloned().unwrap()
}

#[test]
pub(super) fn exam_tool_calls_ask_first_unless_trusted_and_read_only() {
    let (mut model, mut worker, _vault) = ready("mcp-client-exam");
    send(
        &mut model,
        &mut worker,
        Msg::Agent(AgentMsg::Folder("french".into(), true)),
    );
    *NEXT_TOOL.lock().unwrap() = "save";
    send(&mut model, &mut worker, Msg::Agent(AgentMsg::StartExam));
    assert!(
        last_request().contains("tool_call"),
        "the tools are in the instructions"
    );
    let waiting = model
        .state
        .agent
        .mcp
        .approval
        .clone()
        .expect("save waits for the user");
    assert_eq!(waiting.call.tool, "save");
    let mut h = common::views::harness(model);
    h.run_steps(2);
    assert!(
        h.query_all_by_label("Allow Assistant to run tool save on server fake?")
            .count()
            >= 1
    );
    h.get_by_label("Allow this call").click();
    h.run_steps(2);
    let (mut model, effects) = std::mem::take(h.state_mut());
    run_to_idle(&mut model, &mut worker, effects);
    assert!(
        last_request().contains("ran save"),
        "the result went back to the model"
    );
    let chat = &model.state.agent.exam.chat;
    assert_eq!(chat.last().unwrap().content, "What is a cell?");

    send(&mut model, &mut worker, Msg::Agent(AgentMsg::StartExam));
    send(&mut model, &mut worker, mcp(McpMsg::Deny));
    assert!(
        last_request().contains("not run"),
        "a refusal goes back too"
    );
    assert!(model.state.agent.mcp.approval.is_none());

    *NEXT_TOOL.lock().unwrap() = "lookup";
    send(
        &mut model,
        &mut worker,
        mcp(McpMsg::Trust("fake".into(), true)),
    );
    send(&mut model, &mut worker, Msg::Agent(AgentMsg::StartExam));
    assert!(
        model.state.agent.mcp.approval.is_none(),
        "trusted read-only tools do not ask"
    );
    assert!(last_request().contains("ran lookup"));
    assert_eq!(
        model.state.agent.exam.chat.last().unwrap().content,
        "What is a cell?"
    );

    send(&mut model, &mut worker, Msg::Agent(AgentMsg::PrepareWiki));
    assert!(
        last_request().contains("ran lookup"),
        "a wiki task can use the tools as well"
    );
    let why = model.state.agent.error.clone().unwrap_or_default();
    assert!(
        why.contains("JSON proposal"),
        "the fake model never proposes: {why}"
    );
}
