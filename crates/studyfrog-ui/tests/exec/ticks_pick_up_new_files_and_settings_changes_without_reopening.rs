use super::*;

#[test]
pub(super) fn ticks_pick_up_new_files_and_settings_changes_without_reopening() {
    let vault = sample_vault("poll");
    let mut worker = worker_new(None);
    let mut model = Model::default();
    let fx = apply(
        &mut model,
        Msg::Vault(MsgVault::OpenRecent(vault.path.display().to_string())),
    );
    run_to_idle(&mut model, &mut worker, fx);
    let inbox = |m: &Model| m.state.vault.as_ref().unwrap().overview.inbox_items;
    assert_eq!(inbox(&model), 1);

    let fx = apply(&mut model, Msg::Vault(MsgVault::Tick));
    run_to_idle(&mut model, &mut worker, fx);
    assert!(
        !model.state.polling,
        "a quiet poll changes nothing and ends"
    );

    fs::write(
        vault.path.join("new.md"),
        "---\nid: 0000000000000000000000000Z\nkind: note\ntitle: New\n---\n",
    )
    .unwrap();
    fs::write(
        vault.path.join("studyfrog.toml"),
        "[srs]\nscheduler = \"sm2\"\n",
    )
    .unwrap();
    let fx = apply(&mut model, Msg::Vault(MsgVault::Tick));
    run_to_idle(&mut model, &mut worker, fx);
    let v = model.state.vault.as_ref().unwrap();
    assert_eq!(v.overview.inbox_items, 2);
    assert_eq!(
        v.settings.scheduler,
        studyfrog_core::scheduler::Scheduler::Sm2,
        "settings are re-read on change"
    );
}

#[test]
pub(super) fn an_invalid_studyfrog_toml_does_not_stop_the_vault_from_opening() {
    let vault = sample_vault("badcfg");
    fs::write(
        vault.path.join("studyfrog.toml"),
        "[srs]\nscheduler = \"nope\"\n",
    )
    .unwrap();
    let mut model = Model::default();
    let fx = apply(
        &mut model,
        Msg::Vault(MsgVault::OpenRecent(vault.path.display().to_string())),
    );
    run_to_idle(&mut model, &mut worker_new(None), fx);
    let v = model.state.vault.as_ref().unwrap();
    assert!(
        v.settings_error.as_ref().unwrap().contains("line 2"),
        "{:?}",
        v.settings_error
    );
    assert_eq!(
        v.settings,
        studyfrog_core::settings::vault_settings_default()
    );
}
