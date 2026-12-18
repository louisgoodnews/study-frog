use super::*;

#[test]
pub(super) fn the_vault_dialog_opens_a_typed_path_and_the_welcome_page_lists_recent_vaults() {
    let mut model = Model::default();
    model.state.app = AppSettings {
        recent: vec!["/v/old".into()],
        ..AppSettings::default()
    };
    let mut h = harness(model);
    h.run();
    assert!(
        h.query_by_label("Vault folder").is_none(),
        "the path is not the first thing asked"
    );
    h.get_by_label("Open or create a vault…").click();
    h.run();
    h.get_by_label("Vault folder").focus();
    h.get_by_label("Vault folder").type_text("/v/new");
    h.run();
    assert_eq!(h.state().0.state.path_input, "/v/new");

    h.get_by_label("Open vault").click();
    h.run_steps(3); // the spinner keeps repainting, so the loop never settles
    assert_eq!(
        h.state().1,
        [Effect::Vault(EffectVault::OpenVault("/v/new".into()))]
    );
    assert!(h.state().0.state.opening);
    assert!(
        h.query_by_label("Opening and indexing the vault…")
            .is_some()
    );

    // A recent vault is one click away (new harness: this one is busy opening).
    let mut model = Model::default();
    model.state.app.recent = vec!["/v/old".into()];
    let mut h = harness(model);
    h.run();
    h.get_by_label("/v/old").click();
    h.run_steps(3);
    assert_eq!(
        h.state().1,
        [Effect::Vault(EffectVault::OpenVault("/v/old".into()))]
    );
}

#[test]
pub(super) fn library_lists_stacks_counts_inbox_and_problems() {
    let mut m = open_model();
    apply(
        &mut m,
        Msg::Library(studyfrog_ui::library_ui::LibraryMsg::Overview(true)),
    );
    let mut h = harness(m);
    h.run();
    for text in [
        "All stacks",
        "French",
        "Maths",
        "2 stacks, 11 items",
        "Inbox: 3 items outside any stack",
        "Problems (1)",
    ] {
        assert!(h.query_all_by_label(text).count() >= 1, "missing {text:?}");
    }
    for text in [
        "sm2 · 20 new / – reviews a day",
        "fsrs (default) · 20 new / – reviews a day",
    ] {
        assert!(
            h.query_by_label_contains(text).is_some(),
            "missing {text:?}"
        );
    }
}

#[test]
pub(super) fn navigation_switches_screens_and_close_vault_returns_to_welcome() {
    let mut h = harness(open_model());
    h.run();
    h.get_by_label("Settings").click();
    h.run();
    assert_eq!(h.state().0.state.screen, Screen::Settings);
    assert!(
        h.query_by_label("Default scheduler").is_some()
            && h.query_by_label("published defaults").is_some()
    );

    h.get_by_label("Rehearse").click();
    h.run();
    assert_eq!(h.state().0.state.screen, Screen::Rehearse);
    h.get_by_label("Items").click();
    h.run();
    assert_eq!(h.state().0.state.screen, Screen::Library);

    h.get_by_label("Profile and vault").click();
    h.run();
    h.get_by_label("Close vault").click();
    h.run();
    assert_eq!(
        (h.state().0.state.screen, h.state().0.state.vault.is_none()),
        (Screen::Welcome, true)
    );
    assert!(
        h.query_by_label("Items").is_none() && h.query_by_label("Folders").is_none(),
        "no navigation without a vault"
    );
}

#[test]
pub(super) fn invalid_vault_settings_are_shown_on_the_settings_screen() {
    let mut m = open_model();
    m.state.vault.as_mut().unwrap().settings_error =
        Some("line 2: scheduler must be \"fsrs\" or \"sm2\"".into());
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Settings)));
    let mut h = harness(m);
    h.run();
    assert!(
        h.query_by_label_contains("studyfrog.toml is not used")
            .is_some()
    );
}
