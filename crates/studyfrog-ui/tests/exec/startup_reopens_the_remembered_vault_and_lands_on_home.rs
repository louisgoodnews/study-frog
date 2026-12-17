use super::*;

#[test]
pub(super) fn startup_reopens_the_remembered_vault_and_lands_on_home() {
    let vault = sample_vault("restore");
    let cfg = temp_dir("cfg");
    fs::write(
        cfg.path.join("app.toml"),
        format!(
            "vault = {:?}\nrecent = [{:?}]\n",
            vault.path.display().to_string(),
            vault.path.display().to_string()
        ),
    )
    .unwrap();
    let mut worker = worker_new(Some(cfg.path.clone()));
    let mut model = Model::default();

    run_to_idle(
        &mut model,
        &mut worker,
        vec![Effect::Vault(EffectVault::LoadAppSettings)],
    );

    let s = &model.state;
    assert_eq!(s.screen, Screen::Home);
    let v = s.vault.as_ref().unwrap();
    let rows: Vec<_> = v
        .overview
        .stacks
        .iter()
        .map(|r| (r.title.as_str(), r.notes, r.cards, r.questions))
        .collect();
    assert_eq!(rows, [("French", 1, 2, 0)]);
    assert_eq!(v.overview.inbox_items, 1);
    assert!(
        vault.path.join(".studyfrog/index.sqlite").exists(),
        "the index lives inside the vault, hidden"
    );
    assert!(
        fs::read_to_string(cfg.path.join("app.toml"))
            .unwrap()
            .contains("recent"),
        "settings were saved again"
    );
}

#[test]
pub(super) fn a_first_run_without_settings_stays_on_the_welcome_screen() {
    let cfg = temp_dir("cfg-empty");
    let mut model = Model::default();
    run_to_idle(
        &mut model,
        &mut worker_new(Some(cfg.path.join("none"))),
        vec![Effect::Vault(EffectVault::LoadAppSettings)],
    );
    assert_eq!(
        (model.state.screen, model.state.vault.is_none()),
        (Screen::Welcome, true)
    );
    assert!(model.state.notice.is_none());
}

#[test]
pub(super) fn opening_a_missing_folder_reports_it_and_a_real_one_works_afterwards() {
    let vault = sample_vault("open");
    let cfg = temp_dir("cfg-open");
    let mut worker = worker_new(Some(cfg.path.clone()));
    let mut model = Model::default();

    apply(
        &mut model,
        Msg::Vault(MsgVault::PathEdited(
            vault.path.join("nope").display().to_string(),
        )),
    );
    let fx = apply(&mut model, Msg::Vault(MsgVault::OpenVaultClicked));
    run_to_idle(&mut model, &mut worker, fx);
    assert_eq!(model.state.screen, Screen::Welcome);
    assert_eq!(model.state.notice.as_ref().unwrap().kind, NoticeKind::Error);
    assert!(
        model
            .state
            .notice
            .as_ref()
            .unwrap()
            .text
            .contains("not a folder")
    );

    apply(
        &mut model,
        Msg::Vault(MsgVault::PathEdited(vault.path.display().to_string())),
    );
    let fx = apply(&mut model, Msg::Vault(MsgVault::OpenVaultClicked));
    run_to_idle(&mut model, &mut worker, fx);
    assert_eq!(model.state.screen, Screen::Home);
    assert_eq!(model.state.app.recent, [vault.path.display().to_string()]);
}
