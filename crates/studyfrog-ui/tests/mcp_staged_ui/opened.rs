use super::*;

pub(super) fn opened(path: &Path) -> (Model, Worker) {
    let mut model = Model::default();
    model.state.app.tutorial_offered = true;
    let mut worker = worker_new(None);
    run_to_idle(
        &mut model,
        &mut worker,
        vec![Effect::Vault(EffectVault::OpenVault(
            path.display().to_string(),
        ))],
    );
    (model, worker)
}

pub(super) fn step(model: &mut Model, worker: &mut Worker, msg: Msg) {
    let fx = apply(model, msg);
    run_to_idle(model, worker, fx);
}

pub(super) fn mcp(m: McpMsg) -> Msg {
    Msg::Agent(AgentMsg::Mcp(m))
}

#[test]
pub(super) fn a_staged_proposal_is_reviewed_applied_and_then_gone() {
    let vault = vault_of("mcp-staged-ui");
    let mut c = ctx(&vault.path);
    let items = json!({"summary": "Two words", "items": [
        {"kind": "card", "stack": "French", "front": "chat", "back": "cat"},
        {"kind": "card", "stack": "French", "front": "chien", "back": "dog"},
    ]});
    call(&mut c, McpPolicy::default(), "vault_propose_items", items);
    call(
        &mut c,
        McpPolicy::default(),
        "diary_log_entry",
        json!({"date": "2026-11-07"}),
    );
    drop(c);
    let before = markdown_files(&vault.path).len();
    let (mut model, mut worker) = opened(&vault.path);
    step(
        &mut model,
        &mut worker,
        Msg::Vault(MsgVault::Navigate(Screen::Agent)),
    );
    assert_eq!(model.state.agent.mcp.staged.len(), 2);
    let id_of = |m: &Model, tool: &str| {
        let s = m.state.agent.mcp.staged.iter();
        s.map(|s| &s.proposal)
            .find(|p| p.tool == tool)
            .unwrap()
            .id
            .clone()
    };
    let (id, diary) = (
        id_of(&model, "vault_propose_items"),
        id_of(&model, "diary_log_entry"),
    );
    step(&mut model, &mut worker, mcp(McpMsg::Review(id.clone())));
    assert_eq!(model.state.agent.tab, AgentTab::Wiki);
    let mut h = common::views::harness(model);
    h.run_steps(2);
    for text in [
        "Proposals from AI tools",
        "Review \"Two words\"",
        "Discard \"Two words\"",
        "Accept change 1: New card in french: chat",
    ] {
        assert!(h.query_all_by_label(text).count() >= 1, "missing {text}");
    }
    h.get_by_label("Accept change 2: New card in french: chien")
        .click();
    h.run_steps(2);
    let (mut model, effects) = std::mem::take(h.state_mut());
    run_to_idle(&mut model, &mut worker, effects);
    step(&mut model, &mut worker, Msg::Agent(AgentMsg::ApplyProposal));
    assert_eq!(model.state.agent.applied.as_ref().unwrap().created, 1);
    assert_eq!(
        markdown_files(&vault.path).len(),
        before + 1,
        "only the accepted card"
    );
    let left: Vec<&str> = model
        .state
        .agent
        .mcp
        .staged
        .iter()
        .map(|s| s.proposal.id.as_str())
        .collect();
    assert_eq!(
        left,
        [diary.as_str()],
        "the applied proposal's file is removed"
    );
    step(&mut model, &mut worker, mcp(McpMsg::Discard(diary)));
    assert!(model.state.agent.mcp.staged.is_empty());
    assert!(
        !vault.path.join("diary").exists(),
        "a discarded entry is never written"
    );
}
