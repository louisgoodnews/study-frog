#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A backup keeps the pictures in `assets/` and the Markdown that refers to them, and a restore brings both back (EPIC-093).

use std::fs;
use std::path::PathBuf;

use studyfrog_service::backup::{BackupOptions, create_backup};
use studyfrog_service::restore::restore_backup;
use studyfrog_service::session::open_vault;

const REFERENCE: &str = "![map](assets/map-1a2b3c4d.png)";

fn scratch(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "studyfrog-backup-pictures-{label}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn seed_vault(vault: &std::path::Path, picture: &[u8]) {
    fs::create_dir_all(vault.join("french")).unwrap();
    fs::create_dir_all(vault.join("assets")).unwrap();
    fs::write(
        vault.join("french/_stack.md"),
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: French\n---\n",
    )
    .unwrap();
    fs::write(
        vault.join("french/card.md"),
        format!("---\nid: 0000000000000000000000000A\nkind: card\ntitle: Map\n---\n{REFERENCE}\n???\nBonjour\n"),
    )
    .unwrap();
    fs::write(vault.join("assets/map-1a2b3c4d.png"), picture).unwrap();
}

#[test]
fn a_backup_and_restore_keep_the_pictures_and_the_references_to_them() {
    let base = scratch("round");
    let vault = base.join("my vault");
    let picture: Vec<u8> = (0..4096_u32).map(|i| (i % 251) as u8).collect();
    seed_vault(&vault, &picture);
    let (session, _) = open_vault(vault.to_str().unwrap()).unwrap();
    let opts = BackupOptions {
        config_dir: None,
        include_keys: false,
        now_ms: 1_800_000_000_000,
        app_version: "0.1.0",
    };
    let report = create_backup(&session, &base.join("backups"), opts).unwrap();

    let target = base.join("restored");
    restore_backup(&report.path, &target, None).unwrap();

    let restored = fs::read(target.join("assets/map-1a2b3c4d.png")).unwrap();
    assert_eq!(
        restored, picture,
        "the picture bytes survive the round trip"
    );
    let card = fs::read_to_string(target.join("french/card.md")).unwrap();
    assert!(
        card.contains(REFERENCE),
        "the item still refers to the picture"
    );
    let _ = fs::remove_dir_all(&base);
}
