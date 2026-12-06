//! A backup keeps app settings whose paths hold backslashes and drive letters, and a restore brings them back.

use std::fs;
use std::path::PathBuf;

use studyfrog_config::app::{parse_app_settings, render_app_settings};
use studyfrog_core::settings::{AppSettings, with_opened_vault};
use studyfrog_service::backup::{BackupOptions, create_backup};
use studyfrog_service::restore::restore_backup;
use studyfrog_service::session::open_vault;

fn scratch(label: &str) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join(format!(
        "studyfrog-backup-paths-{label}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

#[test]
fn settings_with_windows_paths_round_trip_through_a_backup() -> Result<(), String> {
    let base = scratch("windows")?;
    let vault = base.join("my vault");
    fs::create_dir_all(&vault).map_err(|e| e.to_string())?;
    let cfg = base.join("config");
    fs::create_dir_all(&cfg).map_err(|e| e.to_string())?;
    let original = AppSettings {
        vault: Some(r"C:\Users\Study\my vault".to_owned()),
        recent: vec![
            r"D:\Decks\Spanish".to_owned(),
            r"C:\Users\Study\old \ vault".to_owned(),
        ],
        ..AppSettings::default()
    };
    fs::write(cfg.join("app.toml"), render_app_settings(&original)).map_err(|e| e.to_string())?;

    let (session, _) =
        open_vault(vault.to_str().ok_or("vault path is not text")?).map_err(|e| e.to_string())?;
    let opts = BackupOptions {
        config_dir: Some(&cfg),
        include_keys: false,
        now_ms: 1_800_000_000_000,
        app_version: "0.1.0",
    };
    let report = create_backup(&session, &base.join("backups"), opts).map_err(|e| e.to_string())?;

    let target = base.join("restored");
    let new_cfg = base.join("config2");
    restore_backup(&report.path, &target, Some(&new_cfg)).map_err(|e| e.to_string())?;
    let restored_text = fs::read_to_string(new_cfg.join("app.toml")).map_err(|e| e.to_string())?;
    let restored = parse_app_settings(&restored_text).map_err(|e| e.to_string())?;

    let target_text = target.display().to_string();
    assert_eq!(restored, with_opened_vault(&original, &target_text));
    assert!(restored.recent.contains(&r"D:\Decks\Spanish".to_owned()));
    let _ = fs::remove_dir_all(&base);
    Ok(())
}
