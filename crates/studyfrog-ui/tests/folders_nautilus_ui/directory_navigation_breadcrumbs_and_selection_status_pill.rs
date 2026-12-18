use super::*;

#[test]
pub(super) fn directory_navigation_breadcrumbs_and_selection_status_pill() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Folders)));
    m.state.folders.entries = sample_entries();

    // Enter diagnostik folder
    apply(
        &mut m,
        Msg::Folders(FoldersMsg::Browse(BrowseMsg::OpenDir("diagnostik".into()))),
    );
    assert_eq!(m.state.folders.current_dir, "diagnostik");

    // Select ptt.md and verify status pill shows name and size
    apply(
        &mut m,
        Msg::Folders(FoldersMsg::Select("diagnostik/ptt.md".into())),
    );
    let mut h = harness(m);
    h.set_size(eframe::egui::vec2(1280.0, 800.0));
    h.run();
    assert!(h.query_by_label("Path Vault").is_some());
    assert!(h.query_by_label("Path diagnostik").is_some());
    assert!(h.query_all_by_label("ptt").count() >= 1);
    assert!(
        h.query_by_label_contains("\"ptt\" selected (4.0 KB)")
            .is_some()
    );

    // Back returns to vault root; Forward returns to diagnostik; Up returns to root
    h.get_by_label("Folder back").click();
    h.run();
    assert_eq!(h.state().0.state.folders.current_dir, "");
    h.get_by_label("Folder forward").click();
    h.run();
    assert_eq!(h.state().0.state.folders.current_dir, "diagnostik");
    h.get_by_label("Folder up").click();
    h.run();
    assert_eq!(h.state().0.state.folders.current_dir, "");
}

#[test]
pub(super) fn filtering_starring_and_sorting_work_consistently() {
    let mut m = open_model();
    m.state.folders.entries = sample_entries();

    // Filter at root
    apply(
        &mut m,
        Msg::Folders(FoldersMsg::Browse(BrowseMsg::SetFilter("lect".into()))),
    );
    let filtered = visible_dir_entries(&m.state.folders.entries, &m.state.folders);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].rel_path, "lecture.pdf");

    // Clear filter and test starring + starred-only view
    apply(
        &mut m,
        Msg::Folders(FoldersMsg::Browse(BrowseMsg::SetFilter(String::new()))),
    );
    apply(
        &mut m,
        Msg::Folders(FoldersMsg::Browse(BrowseMsg::ToggleStar(
            "diagnostik/ptt.md".into(),
        ))),
    );
    apply(
        &mut m,
        Msg::Folders(FoldersMsg::Browse(BrowseMsg::ToggleStarredOnly)),
    );
    let starred = visible_dir_entries(&m.state.folders.entries, &m.state.folders);
    assert_eq!(starred.len(), 1);
    assert_eq!(starred[0].rel_path, "diagnostik/ptt.md");

    // Sort by Kind toggling
    apply(
        &mut m,
        Msg::Folders(FoldersMsg::Browse(BrowseMsg::ToggleSortColumn(
            SortColumn::Kind,
        ))),
    );
    assert_eq!(m.state.folders.sort, SortOrder::KindAsc);
}
