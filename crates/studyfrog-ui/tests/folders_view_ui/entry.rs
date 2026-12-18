use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn entry(
    rel: &str,
    name: &str,
    is_folder: bool,
    is_stack: bool,
    parent: &str,
    depth: usize,
    kind: EntryKind,
    mtime: i64,
) -> FolderEntry {
    FolderEntry {
        rel_path: rel.into(),
        name: name.into(),
        is_folder,
        is_stack,
        parent: parent.into(),
        depth,
        kind,
        mtime_ns: mtime,
        size_bytes: 0,
    }
}

pub(super) fn sample_entries() -> Vec<FolderEntry> {
    vec![
        entry(
            "french",
            "french",
            true,
            true,
            "",
            0,
            EntryKind::Folder,
            100,
        ),
        entry(
            "french/verbs.md",
            "verbs.md",
            false,
            false,
            "french",
            1,
            EntryKind::Markdown,
            200,
        ),
        entry(
            "french/guide.pdf",
            "guide.pdf",
            false,
            false,
            "french",
            1,
            EntryKind::Pdf,
            300,
        ),
        entry(
            "assets",
            "assets",
            true,
            false,
            "",
            0,
            EntryKind::Folder,
            50,
        ),
        entry(
            "assets/logo.png",
            "logo.png",
            false,
            false,
            "assets",
            1,
            EntryKind::Image,
            60,
        ),
    ]
}

#[test]
pub(super) fn folders_navigation_from_sidebar_and_accessible_names() {
    let mut m = open_model();
    m.state.folders.view_mode = FoldersViewMode::Tree;
    m.state.folders.entries = sample_entries();
    m.state.folders.expanded.insert("french".into());
    m.state.folders.expanded.insert("assets".into());

    let mut h = harness(m);
    h.run();
    h.get_by_label("Folders").click();
    h.run();

    assert_eq!(h.state().0.state.screen, Screen::Folders);
    assert_all_named(&h, "folders screen");
    assert!(h.query_by_label("New note").is_some());
    assert!(h.query_by_label("New folder").is_some());
    assert!(h.query_by_label("Expand all").is_some());
    assert!(h.query_by_label("Collapse all").is_some());
}

#[test]
pub(super) fn folders_tree_renders_badges_and_strips_markdown_extension() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Folders)));
    m.state.folders.view_mode = FoldersViewMode::Tree;
    m.state.folders.entries = sample_entries();
    m.state.folders.expanded.insert("french".into());
    m.state.folders.expanded.insert("assets".into());

    let mut h = harness(m);
    h.run();

    // Stack folder has [S] badge, normal folder has [F]
    assert!(h.query_by_label("[S]").is_some());
    assert!(h.query_by_label("[F]").is_some());

    // Markdown extension is stripped in display: "verbs", not "verbs.md"
    assert!(h.query_by_label("verbs").is_some());
    assert!(h.query_by_label("verbs.md").is_none());

    // Attachments show kind badges
    assert!(h.query_by_label("[PDF]").is_some());
    assert!(h.query_by_label("guide.pdf").is_some());
    assert!(h.query_by_label("[IMG]").is_some());
    assert!(h.query_by_label("logo.png").is_some());
}
