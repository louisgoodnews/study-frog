use super::*;

#[test]
pub(super) fn the_wiki_folder_is_not_indexed_as_items() {
    let root = temp("index");
    fs::create_dir_all(root.join("wiki")).unwrap();
    fs::write(root.join("wiki/notes.md"), "# Notes\nno front matter\n").unwrap();
    let (_session, info) = open_vault(root.to_str().unwrap()).unwrap();
    assert!(
        info.overview.problems.is_empty(),
        "{:?}",
        info.overview.problems
    );
    assert_eq!(info.overview.inbox_items, 0);
    assert_eq!(list_user_pages(&root).unwrap().len(), 1);
    let _ = fs::remove_dir_all(&root);
}

#[test]
pub(super) fn help_pages_join_the_assistant_context_within_the_budget_and_page_changes_apply() {
    use studyfrog_agent::wiki::Change;
    use studyfrog_service::agent_help::{apply_page, with_help_pages};
    use studyfrog_service::agent_vault::{CONTEXT_BUDGET, WikiContext};
    let pages = [
        own("Plan", "# Plan\nRead daily."),
        own("Big", &"x".repeat(10)),
    ];
    let ctx = with_help_pages(WikiContext::default(), &pages);
    assert_eq!(ctx.items.len(), 2);
    assert_eq!(ctx.items[0].uid, "help:Plan");
    assert_eq!(ctx.items[0].title, "Plan");
    let full = WikiContext {
        chars: CONTEXT_BUDGET,
        ..WikiContext::default()
    };
    assert_eq!(with_help_pages(full, &pages).left_out, 2);

    let root = temp("agent");
    let create = Change::CreatePage {
        name: "Plan".into(),
        text: "# Plan".into(),
    };
    apply_page(&root, &create).unwrap();
    assert!(apply_page(&root, &create).is_err(), "never overwrites");
    let update = Change::UpdatePage {
        name: "Plan".into(),
        text: "# Plan\nv2".into(),
    };
    apply_page(&root, &update).unwrap();
    assert_eq!(list_user_pages(&root).unwrap()[0].text, "# Plan\nv2");
    let gone = Change::UpdatePage {
        name: "Gone".into(),
        text: "x".into(),
    };
    assert!(apply_page(&root, &gone).is_err());
    assert!(!root.join("wiki/Gone.md").exists());
    let _ = fs::remove_dir_all(&root);
}
