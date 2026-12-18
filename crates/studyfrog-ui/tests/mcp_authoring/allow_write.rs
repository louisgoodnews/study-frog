use super::*;

pub(super) const ALLOW_WRITE: McpPolicy = McpPolicy {
    allow_write: true,
    allow_destructive: false,
};

pub(super) fn ids() -> IdSource {
    IdSource {
        now_ms: 1_800_000_000_000,
        random: [3; 10],
    }
}

pub(super) fn names(c: &mut VaultCtx, policy: McpPolicy) -> Vec<String> {
    let answer = session(c, policy, &[request(1, "tools/list", &Value::Null)]).remove(0);
    answer["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
pub(super) fn authoring_tools_are_listed_without_permission_but_structural_ones_are_not() {
    let vault = sample_vault("mcp-list-authoring");
    let mut c = ctx(&vault.path);
    let default = names(&mut c, McpPolicy::default());
    for staged in [
        "vault_propose_items",
        "note_extract_inline_cards",
        "diary_log_entry",
        "calendar_plan_session",
    ] {
        assert!(default.contains(&staged.to_owned()), "{staged}");
    }
    assert!(!default.contains(&"vault_delete_item".to_owned()));
    assert!(!names(&mut c, ALLOW_WRITE).contains(&"vault_move_stack".to_owned()));
    let all = McpPolicy {
        allow_write: true,
        allow_destructive: true,
    };
    let listed = session(&mut c, all, &[request(1, "tools/list", &Value::Null)]).remove(0);
    let delete = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "vault_delete_item")
        .unwrap()
        .clone();
    assert_eq!(delete["annotations"]["destructiveHint"], true);
    assert_eq!(delete["annotations"]["readOnlyHint"], false);
}

#[test]
pub(super) fn proposed_items_are_staged_checked_and_written_only_when_applied() {
    let vault = sample_vault("mcp-propose");
    let mut c = ctx(&vault.path);
    let before = markdown_files(&vault.path);
    let answer = call(
        &mut c,
        McpPolicy::default(),
        "vault_propose_items",
        json!({"summary": "Greetings", "items": [
            {"kind": "card", "stack": "French", "front": "Hello", "back": "Bonjour\\nor Salut"},
            {"kind": "question", "stack": "french", "prompt": "Say goodbye", "reference": "Au revoir"},
            {"kind": "card", "stack": "Latin", "front": "x", "back": "y"},
        ], "csv": "stack,kind,front,back\nfrench,card,Thanks,Merci\n"}),
    );
    assert_eq!(answer["changes"], 3, "{answer}");
    assert_eq!(
        answer["rejected"].as_array().unwrap().len(),
        1,
        "Latin is no stack"
    );
    assert_eq!(markdown_files(&vault.path), before, "nothing written yet");
    let staged = list_staged(&c.session).unwrap();
    assert_eq!(staged.len(), 1);
    let p = &staged[0].proposal;
    assert_eq!(
        (p.tool.as_str(), p.summary.as_str()),
        ("vault_propose_items", "Greetings")
    );
    let done = apply_changes(
        &mut c.session,
        &p.changes,
        ids(),
        studyfrog_core::time::UnixMs(now()),
    );
    assert_eq!((done.created, done.failed.len()), (3, 0), "{done:?}");
    remove_staged(&c.session.root, &p.id).unwrap();
    assert!(list_staged(&c.session).unwrap().is_empty());
    let after = markdown_files(&vault.path);
    assert_eq!(after.len(), before.len() + 3);
    let card = after
        .iter()
        .find(|(_, t)| String::from_utf8_lossy(t).contains("Bonjour"))
        .unwrap();
    assert!(
        String::from_utf8_lossy(card.1).contains("Bonjour\nor Salut"),
        "new line written out"
    );
}

#[test]
pub(super) fn with_permission_to_write_items_are_written_directly() {
    let vault = sample_vault("mcp-propose-write");
    let mut c = ctx(&vault.path);
    let answer = call(
        &mut c,
        ALLOW_WRITE,
        "vault_propose_items",
        json!({"items": [{"kind": "note", "stack": "French", "title": "Verbs", "body": "Être and avoir."}]}),
    );
    assert_eq!(answer["applied"]["created"], 1, "{answer}");
    assert!(list_staged(&c.session).unwrap().is_empty());
    assert!(vault.path.join("french").read_dir().unwrap().count() > 4);
}
