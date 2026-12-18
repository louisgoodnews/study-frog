use super::*;

#[test]
pub(super) fn the_welcome_page_greets_instead_of_asking_for_a_path_and_the_toast_opens_the_vault_dialog()
 {
    let mut m = Model::default();
    apply(
        &mut m,
        Msg::Vault(MsgVault::Started {
            app: AppSettings::default(),
            error: None,
        }),
    );
    let mut h = harness(m);
    h.run();
    assert!(h.query_by_label("Welcome to StudyFrog").is_some());
    assert!(
        h.query_by_label("Vault folder").is_none(),
        "no path field up front"
    );
    assert!(
        h.query_by_label_contains("Set up your vault").is_some(),
        "the toast is on screen"
    );
    assert_all_named(&h, "first launch");
    h.get_by_label_contains("Set up your vault").click();
    h.run();
    assert_eq!(h.state().0.state.modal, Some(Modal::Vault));
    assert!(h.query_by_label("Vault folder").is_some() && h.query_by_label("Open vault").is_some());
    assert!(
        h.query_by_label_contains("Set up your vault").is_none(),
        "the toast went away"
    );
}

#[test]
pub(super) fn a_toast_can_be_dismissed_without_opening_anything() {
    let mut m = Model::default();
    apply(
        &mut m,
        Msg::Vault(MsgVault::Started {
            app: AppSettings::default(),
            error: None,
        }),
    );
    let mut h = harness(m);
    h.run();
    h.get_by_label("Dismiss notification").click();
    h.run();
    assert!(h.state().0.state.toasts.is_empty() && h.state().0.state.modal.is_none());
}

#[test]
pub(super) fn the_library_shows_nested_stacks_as_a_tree_with_the_inner_ones_under_their_parent() {
    let mut m = open_model();
    let v = m.state.vault.as_mut().unwrap();
    let mut verbs = common::views::stack("Verbs", "french/verbs", 0, 1);
    verbs.parent = Some("french".into());
    v.overview.stacks.insert(1, verbs);
    m.state.app.stack_tabs = vec!["french:list".into()];
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::Select(studyfrog_ui::state::Selection::Stack(
            "french".into(),
        ))),
    );
    let mut h = harness(m);
    h.run();
    assert!(h.query_all_by_label("Verbs").count() >= 1);
    assert!(
        h.query_by_label("Stacks inside:").is_some(),
        "the open stack lists its inner stacks"
    );
    h.get_all_by_label("Verbs").last().unwrap().click();
    h.run();
    assert_eq!(
        h.state().0.state.browser.selection,
        studyfrog_ui::state::Selection::Stack("french/verbs".into())
    );
}
