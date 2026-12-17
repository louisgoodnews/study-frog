use super::*;

#[test]
pub(super) fn a_change_by_an_ai_tool_is_undone_from_the_assistant() {
    let vault = vault_of("mcp-undo-ui");
    let before = markdown_files(&vault.path);
    let mut c = ctx(&vault.path);
    let all = McpPolicy {
        allow_write: true,
        allow_destructive: true,
    };
    call(
        &mut c,
        all,
        "vault_delete_item",
        json!({"item": format_ulid(Uid(11))}),
    );
    drop(c);
    let (mut model, mut worker) = opened(&vault.path);
    step(
        &mut model,
        &mut worker,
        Msg::Vault(MsgVault::Navigate(Screen::Agent)),
    );
    step(
        &mut model,
        &mut worker,
        Msg::Agent(AgentMsg::Tab(AgentTab::Wiki)),
    );
    let (id, label, _) = model.state.agent.mcp.undo[0].clone();
    let mut h = common::views::harness(model);
    h.run_steps(2);
    assert!(h.query_all_by_label("Changes by AI tools").count() >= 1);
    h.get_by_label(&format!("Undo: {label}")).click();
    h.run_steps(2);
    let (mut model, effects) = std::mem::take(h.state_mut());
    assert!(
        effects.iter().any(|e| matches!(e, Effect::Agent(_))),
        "{id}"
    );
    run_to_idle(&mut model, &mut worker, effects);
    assert!(model.state.agent.mcp.undo.is_empty());
    assert_eq!(markdown_files(&vault.path), before);
}
