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
    size_bytes: u64,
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
        size_bytes,
    }
}

pub(super) fn sample_entries() -> Vec<FolderEntry> {
    vec![
        entry(
            "diagnostik",
            "diagnostik",
            true,
            true,
            "",
            0,
            EntryKind::Folder,
            200,
            0,
        ),
        entry(
            "diary",
            "diary",
            true,
            false,
            "",
            0,
            EntryKind::Folder,
            100,
            0,
        ),
        entry(
            "lecture.pdf",
            "lecture.pdf",
            false,
            false,
            "",
            0,
            EntryKind::Pdf,
            300,
            2_500_000,
        ),
        entry(
            "diagnostik/ptt.md",
            "ptt.md",
            false,
            false,
            "diagnostik",
            1,
            EntryKind::Markdown,
            400,
            4096,
        ),
        entry(
            "diagnostik/chart.png",
            "chart.png",
            false,
            false,
            "diagnostik",
            1,
            EntryKind::Image,
            350,
            120_000,
        ),
    ]
}

#[test]
pub(super) fn grid_and_list_views_switch_cleanly_and_keep_accessible_names() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Folders)));
    m.state.folders.entries = sample_entries();

    let mut h = harness(m);
    h.set_size(eframe::egui::vec2(1280.0, 800.0));
    h.run();

    // Default is Grid view showing root items and status pill
    assert_eq!(h.state().0.state.folders.view_mode, FoldersViewMode::Grid);
    assert!(h.query_all_by_label("diagnostik").count() >= 1);
    assert!(h.query_all_by_label("lecture.pdf").count() >= 1);
    assert!(h.query_by_label_contains("3 items in view").is_some());
    assert_all_named(&h, "folders grid view");

    // Switch to List view via View Switcher
    h.get_by_label("List view").click();
    h.run();
    assert_eq!(h.state().0.state.folders.view_mode, FoldersViewMode::List);
    assert!(h.query_by_label("Sort by Name").is_some());
    assert!(h.query_by_label("Sort by Type").is_some());
    assert!(h.query_by_label("Sort by Size").is_some());
    assert!(h.query_by_label("Sort by Modified").is_some());
    assert_all_named(&h, "folders list view");

    // Click Sort by Size column header
    h.get_by_label("Sort by Size").click();
    h.run();
    assert_eq!(h.state().0.state.folders.sort, SortOrder::SizeDesc);

    // Click again reverses to SizeAsc
    h.get_by_label("Sort by Size").click();
    h.run();
    assert_eq!(h.state().0.state.folders.sort, SortOrder::SizeAsc);
}
