use super::*;

#[test]
pub(super) fn a_delete_by_an_ai_tool_goes_to_the_trash_not_the_undo_list() {
    let vault = vault_of("mcp-trash-ui");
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
    let (model, _worker) = opened(&vault.path);
    assert!(model.state.agent.mcp.undo.is_empty());
    let trashed = studyfrog_service::trash_expiry::list_trash(&vault.path).unwrap();
    assert_eq!(trashed.len(), 1, "the deleted item is in the trash");
}
