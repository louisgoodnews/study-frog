use super::*;

pub(super) fn opts<'a>(cfg: Option<&'a Path>, keys: bool) -> BackupOptions<'a> {
    BackupOptions {
        config_dir: cfg,
        include_keys: keys,
        now_ms: 1_800_000_000_000,
        app_version: "0.1.0",
    }
}

#[test]
pub(super) fn a_backup_restores_the_files_the_database_and_the_settings_into_a_new_folder() {
    let base = scratch("round");
    let vault = make_vault(&base);
    let cfg = base.join("config");
    fs::create_dir_all(&cfg).unwrap();
    fs::write(
        cfg.join("app.toml"),
        format!(
            "vault = \"{}\"\nreading_wpm = 300\n",
            vault.display().to_string().replace('\\', "\\\\")
        ),
    )
    .unwrap();
    fs::write(cfg.join("secrets.toml"), "openai = \"sk-secret\"\n").unwrap();
    let (session, _) = open_vault(vault.to_str().unwrap()).unwrap();
    let ids = IdSource {
        now_ms: 1_800_000_000_000,
        random: [3; 10],
    };
    let board = board_or_default(&mut { session }, ids).unwrap();
    assert!(!board.columns.is_empty());
    let (session, _) = open_vault(vault.to_str().unwrap()).unwrap();

    let dest = base.join("backups");
    let report = create_backup(&session, &dest, opts(Some(&cfg), false)).unwrap();
    assert!(
        report
            .path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("studyfrog-my-vault-")
    );
    let m = read_manifest(&report.path).unwrap();
    assert_eq!(
        (m.files, m.has_settings, m.has_keys, m.vault_name.as_str()),
        (4, true, false, "my vault")
    );
    assert_eq!(m, report.manifest);
    assert!(
        !fs::read(&report.path)
            .unwrap()
            .windows(9)
            .any(|w| w == b"sk-secret"),
        "keys are left out unless asked"
    );

    let target = base.join("restored");
    let new_cfg = base.join("config2");
    let r = restore_backup(&report.path, &target, Some(&new_cfg)).unwrap();
    assert_eq!(
        (r.files, r.settings_restored, r.keys_restored),
        (4, true, false)
    );
    assert_eq!(
        fs::read(target.join("assets/p.png")).unwrap(),
        vec![7_u8; 1000]
    );
    assert!(
        fs::read_to_string(target.join("deck/c1.md"))
            .unwrap()
            .contains("title: C1")
    );
    let settings = fs::read_to_string(new_cfg.join("app.toml")).unwrap();
    assert!(
        settings.contains("reading_wpm = 300")
            && parse_app_settings(&settings).ok().and_then(|s| s.vault)
                == Some(target.display().to_string()),
        "{settings}"
    );
    let (restored, _) = open_vault(target.to_str().unwrap()).unwrap();
    let again = board_or_default(&mut { restored }, ids).unwrap();
    assert_eq!(
        again, board,
        "the board lives in the database and came back"
    );
    let _ = fs::remove_dir_all(&base);
}

#[cfg(unix)]
#[test]
pub(super) fn keys_are_included_only_on_request_and_restored_private() {
    use std::os::unix::fs::PermissionsExt;
    let base = scratch("keys");
    let vault = make_vault(&base);
    let cfg = base.join("config");
    fs::create_dir_all(&cfg).unwrap();
    fs::write(cfg.join("secrets.toml"), "openai = \"sk-secret\"\n").unwrap();
    let (session, _) = open_vault(vault.to_str().unwrap()).unwrap();
    let report = create_backup(&session, &base.join("b"), opts(Some(&cfg), true)).unwrap();
    assert!(report.manifest.has_keys);
    let cfg2 = base.join("config2");
    fs::create_dir_all(&cfg2).unwrap();
    fs::write(cfg2.join("secrets.toml"), "old = 1\n").unwrap();
    let r = restore_backup(&report.path, &base.join("restored"), Some(&cfg2)).unwrap();
    assert!(r.keys_restored);
    assert_eq!(
        fs::metadata(cfg2.join("secrets.toml"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    assert!(
        fs::read_to_string(cfg2.join("secrets.toml"))
            .unwrap()
            .contains("sk-secret")
    );
    assert_eq!(
        fs::read_to_string(cfg2.join("secrets.toml.before-restore")).unwrap(),
        "old = 1\n",
        "the old keys are kept"
    );
    let _ = fs::remove_dir_all(&base);
}
