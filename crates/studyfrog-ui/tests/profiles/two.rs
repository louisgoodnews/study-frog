use super::*;

pub(super) fn two() -> Profiles {
    Profiles {
        current: "Default".into(),
        names: vec!["Default".into(), "School".into()],
    }
}

pub(super) fn model() -> Model {
    let mut m = open_model();
    apply(&mut m, Msg::Profile(ProfileMsg::Loaded(two())));
    m
}

#[test]
pub(super) fn creating_checks_the_name_and_switching_closes_the_vault_and_opens_the_profiles_own() {
    let mut m = model();
    apply(&mut m, Msg::Profile(ProfileMsg::Draft("school".into())));
    assert!(apply(&mut m, Msg::Profile(ProfileMsg::Create)).is_empty());
    assert!(m.state.notice.as_ref().unwrap().text.contains("already"));
    apply(&mut m, Msg::Profile(ProfileMsg::Draft("Work".into())));
    assert_eq!(
        apply(&mut m, Msg::Profile(ProfileMsg::Create)),
        [Effect::Backup(EffectBackup::CreateProfile("Work".into()))]
    );
    assert!(
        apply(&mut m, Msg::Profile(ProfileMsg::Switch("Default".into()))).is_empty(),
        "already in use"
    );
    assert_eq!(
        apply(&mut m, Msg::Profile(ProfileMsg::Switch("School".into()))),
        [Effect::Backup(EffectBackup::SwitchProfile("School".into()))]
    );

    let school = Profiles {
        current: "School".into(),
        ..two()
    };
    let app = AppSettings {
        first_run: false,
        vault: Some("/v/school".into()),
        ..AppSettings::default()
    };
    let fx = apply(
        &mut m,
        Msg::Profile(ProfileMsg::Changed(Ok(Box::new((school, app))))),
    );
    assert_eq!(m.state.profiles.list.current, "School");
    assert!(
        m.state.vault.is_none() && m.state.screen == Screen::Welcome
            || fx.contains(&Effect::Vault(EffectVault::OpenVault("/v/school".into())))
    );
    assert!(
        fx.contains(&Effect::Vault(EffectVault::OpenVault("/v/school".into()))),
        "{fx:?}"
    );
}

#[test]
pub(super) fn deleting_needs_a_second_click_and_failures_are_reported() {
    let mut m = model();
    assert!(apply(&mut m, Msg::Profile(ProfileMsg::ConfirmDelete)).is_empty());
    apply(&mut m, Msg::Profile(ProfileMsg::AskDelete("School".into())));
    apply(&mut m, Msg::Profile(ProfileMsg::CancelDelete));
    assert!(
        apply(&mut m, Msg::Profile(ProfileMsg::ConfirmDelete)).is_empty(),
        "cancelled"
    );
    apply(&mut m, Msg::Profile(ProfileMsg::AskDelete("School".into())));
    assert_eq!(
        apply(&mut m, Msg::Profile(ProfileMsg::ConfirmDelete)),
        [Effect::Backup(EffectBackup::DeleteProfile("School".into()))]
    );
    apply(&mut m, Msg::Profile(ProfileMsg::Changed(Err("no".into()))));
    assert!(m.state.notice.as_ref().unwrap().text.contains("no"));
}

#[test]
pub(super) fn the_profile_menu_lists_profiles_and_has_no_vault_path() {
    let mut m = model();
    apply(&mut m, Msg::Chrome(ChromeMsg::ToggleMenu(Menu::Profile)));
    let mut h = harness(m);
    h.run_steps(2);
    for text in [
        "Profile: Default",
        "Switch to School",
        "Delete School",
        "New profile",
        "Create profile",
    ] {
        assert!(h.query_by_label(text).is_some(), "missing {text}");
    }
    assert!(
        h.query_by_label("/v/notes").is_none(),
        "the vault path is not shown"
    );
    h.get_by_label("Delete School").click();
    h.run_steps(2);
    assert!(h.query_by_label("Really delete School").is_some());
    h.get_by_label("Switch to School").click();
    h.run_steps(2);
    assert!(
        h.state()
            .1
            .contains(&Effect::Backup(EffectBackup::SwitchProfile(
                "School".into()
            )))
    );
    assert_all_named(&h, "profile menu");
}

pub(super) fn root(label: &str) -> std::path::PathBuf {
    let root =
        std::env::temp_dir().join(format!("studyfrog-profiles-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("app.toml"), "vault = \"/v/default\"\n").unwrap();
    root
}
