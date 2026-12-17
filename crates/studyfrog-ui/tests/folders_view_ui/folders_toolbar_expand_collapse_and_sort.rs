use super::*;

#[test]
pub(super) fn folders_toolbar_expand_collapse_and_sort() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Folders)));
    m.state.folders.view_mode = FoldersViewMode::Tree;
    m.state.folders.entries = sample_entries();

    let mut h = harness(m);
    h.run();

    // Expand all adds folders to expanded set
    h.get_by_label("Expand all").click();
    h.run();
    assert!(h.state().0.state.folders.expanded.contains("french"));
    assert!(h.state().0.state.folders.expanded.contains("assets"));

    // Collapse all empties expanded set
    h.get_by_label("Collapse all").click();
    h.run();
    assert!(h.state().0.state.folders.expanded.is_empty());

    // Sort order message
    apply(
        &mut h.state_mut().0,
        Msg::Folders(FoldersMsg::SetSort(SortOrder::NameDesc)),
    );
    assert_eq!(h.state().0.state.folders.sort, SortOrder::NameDesc);
}

#[test]
pub(super) fn folders_keyboard_navigation_and_rename() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Folders)));
    m.state.folders.entries = sample_entries();
    m.state.folders.expanded.insert("french".into());

    // Select first entry
    apply(&mut m, Msg::Folders(FoldersMsg::Select("french".into())));
    assert_eq!(m.state.folders.selected.as_deref(), Some("french"));

    // Arrow Down moves to guide.pdf
    apply(
        &mut m,
        Msg::Folders(FoldersMsg::KeyAction(FoldersKey::Down)),
    );
    assert_eq!(
        m.state.folders.selected.as_deref(),
        Some("french/guide.pdf")
    );

    // Arrow Down moves to verbs.md
    apply(
        &mut m,
        Msg::Folders(FoldersMsg::KeyAction(FoldersKey::Down)),
    );
    assert_eq!(m.state.folders.selected.as_deref(), Some("french/verbs.md"));

    // Arrow Up moves back to guide.pdf
    apply(&mut m, Msg::Folders(FoldersMsg::KeyAction(FoldersKey::Up)));
    assert_eq!(
        m.state.folders.selected.as_deref(),
        Some("french/guide.pdf")
    );

    // Arrow Up moves back to french
    apply(&mut m, Msg::Folders(FoldersMsg::KeyAction(FoldersKey::Up)));
    assert_eq!(m.state.folders.selected.as_deref(), Some("french"));

    // Arrow Left collapses french
    apply(
        &mut m,
        Msg::Folders(FoldersMsg::KeyAction(FoldersKey::Left)),
    );
    assert!(!m.state.folders.expanded.contains("french"));

    // Arrow Right expands french
    apply(
        &mut m,
        Msg::Folders(FoldersMsg::KeyAction(FoldersKey::Right)),
    );
    assert!(m.state.folders.expanded.contains("french"));

    // F2 starts inline rename
    apply(&mut m, Msg::Folders(FoldersMsg::KeyAction(FoldersKey::F2)));
    assert_eq!(
        m.state.folders.renaming,
        Some(("french".into(), "french".into()))
    );
}
