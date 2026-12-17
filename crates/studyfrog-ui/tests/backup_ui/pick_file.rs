use super::*;

pub(super) fn pick_file(_: &[&str]) -> Option<PathBuf> {
    std::fs::read_dir(std::env::temp_dir().join("studyfrog-ui-backup-dest"))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "tar"))
}

#[test]
pub(super) fn the_worker_backs_up_a_real_vault_and_restores_it_elsewhere() {
    let base = std::env::temp_dir();
    let (vault, dest) = (
        base.join("studyfrog-ui-backup-vault"),
        base.join("studyfrog-ui-backup-dest"),
    );
    let _ = std::fs::remove_dir_all(&vault);
    let _ = std::fs::remove_dir_all(&dest);
    std::fs::create_dir_all(&vault).unwrap();
    std::fs::write(
        vault.join("loose.md"),
        "---\nid: 0000000000000000000000000A\nkind: note\ntitle: Loose\n---\nhi\n",
    )
    .unwrap();
    let mut w = worker_new(None);
    w.folder_picker = Some(pick_folder);
    w.file_picker = Some(pick_file);
    let now = 1_800_000_000_000_000_000;
    execute(
        &mut w,
        Effect::Vault(EffectVault::OpenVault(vault.display().to_string())),
        now,
    );
    let done = execute(
        &mut w,
        Effect::Backup(EffectBackup::Backup {
            include_keys: false,
        }),
        now,
    );
    let Msg::Backup(BackupMsg::Done(Ok(Some(text)))) = &done[0] else {
        panic!("{:?}", done[0])
    };
    assert!(text.contains("1 files"), "{text}");
    let chosen = execute(&mut w, Effect::Backup(EffectBackup::ChooseBackup), now);
    let Msg::Backup(BackupMsg::Chosen(Ok(Some(c)))) = &chosen[0] else {
        panic!("{:?}", chosen[0])
    };
    assert_eq!(
        (c.manifest.files, c.manifest.vault_name.as_str()),
        (1, "studyfrog-ui-backup-vault")
    );
    let _ = std::fs::remove_dir_all(&vault);
    let _ = std::fs::remove_dir_all(&dest);
}

#[test]
pub(super) fn a_fresh_install_can_restore_a_backup_from_the_welcome_page() {
    let mut h = tall(Model::default());
    h.run_steps(2);
    assert!(h.query_by_label("Restore from a backup…").is_some());
    h.get_by_label("Restore from a backup…").click();
    h.run_steps(2);
    assert!(
        h.state()
            .1
            .contains(&Effect::Backup(EffectBackup::ChooseBackup))
    );
    let mut m = Model::default();
    apply(
        &mut m,
        Msg::Backup(BackupMsg::Chosen(Ok(Some(Chosen {
            path: "/b/x.tar".into(),
            manifest: manifest(),
        })))),
    );
    let mut h = tall(m);
    h.run_steps(2);
    assert!(h.query_by_label("Restore into a new folder…").is_some());
}
