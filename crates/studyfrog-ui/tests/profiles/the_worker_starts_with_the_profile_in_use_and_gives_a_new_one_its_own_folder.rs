use super::*;

#[test]
pub(super) fn the_worker_starts_with_the_profile_in_use_and_gives_a_new_one_its_own_folder() {
    let root = root("make");
    let mut w = worker_new(Some(root.clone()));
    let start = execute(&mut w, Effect::Vault(EffectVault::LoadAppSettings), 0);
    assert!(matches!(&start[0], Msg::Profile(ProfileMsg::Loaded(p)) if p.current == "Default"));
    assert!(
        matches!(&start[1], Msg::Vault(MsgVault::Started { app, .. }) if app.vault.as_deref() == Some("/v/default"))
    );
    let made = execute(
        &mut w,
        Effect::Backup(EffectBackup::CreateProfile("Exam prep".into())),
        0,
    );
    let Msg::Profile(ProfileMsg::Changed(Ok(both))) = &made[0] else {
        panic!("{:?}", made[0])
    };
    let (p, app) = &**both;
    assert_eq!((p.current.as_str(), app.vault.clone()), ("Exam prep", None));
    assert!(
        root.join("profiles/exam-prep/app.toml").is_file() && root.join("profiles.toml").is_file()
    );
    assert_eq!(
        w.config_dir.as_deref(),
        Some(root.join("profiles/exam-prep").as_path())
    );
    let back = execute(
        &mut w,
        Effect::Backup(EffectBackup::SwitchProfile("Default".into())),
        0,
    );
    let Msg::Profile(ProfileMsg::Changed(Ok(both))) = &back[0] else {
        panic!("{:?}", back[0])
    };
    let app = &both.1;
    assert_eq!(
        app.vault.as_deref(),
        Some("/v/default"),
        "the default profile kept its own settings"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
pub(super) fn the_worker_refuses_unknown_and_protected_profiles_and_deletes_the_rest() {
    let root = root("drop");
    let mut w = worker_new(Some(root.clone()));
    execute(&mut w, Effect::Vault(EffectVault::LoadAppSettings), 0);
    execute(
        &mut w,
        Effect::Backup(EffectBackup::CreateProfile("Exam prep".into())),
        0,
    );
    execute(
        &mut w,
        Effect::Backup(EffectBackup::SwitchProfile("Default".into())),
        0,
    );
    let bad = execute(
        &mut w,
        Effect::Backup(EffectBackup::SwitchProfile("Ghost".into())),
        0,
    );
    assert!(
        matches!(&bad[0], Msg::Profile(ProfileMsg::Changed(Err(e))) if e.contains("no profile"))
    );
    let protected = execute(
        &mut w,
        Effect::Backup(EffectBackup::DeleteProfile("Default".into())),
        0,
    );
    assert!(matches!(
        &protected[0],
        Msg::Profile(ProfileMsg::Changed(Err(_)))
    ));
    let gone = execute(
        &mut w,
        Effect::Backup(EffectBackup::DeleteProfile("Exam prep".into())),
        0,
    );
    assert!(matches!(&gone[0], Msg::Profile(ProfileMsg::Changed(Ok(_)))));
    assert!(!root.join("profiles/exam-prep").exists());
    let mut again = worker_new(Some(root.clone()));
    let start = execute(&mut again, Effect::Vault(EffectVault::LoadAppSettings), 0);
    assert!(matches!(&start[0], Msg::Profile(ProfileMsg::Loaded(p)) if p.names == ["Default"]));
    let _ = std::fs::remove_dir_all(&root);
}
