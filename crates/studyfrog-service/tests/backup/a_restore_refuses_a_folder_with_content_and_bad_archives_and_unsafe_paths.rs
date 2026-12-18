use super::*;

#[test]
pub(super) fn a_restore_refuses_a_folder_with_content_and_bad_archives_and_unsafe_paths() {
    let base = scratch("refuse");
    let vault = make_vault(&base);
    let (session, _) = open_vault(vault.to_str().unwrap()).unwrap();
    let report = create_backup(&session, &base.join("b"), opts(None, false)).unwrap();
    let full = base.join("full");
    fs::create_dir_all(&full).unwrap();
    fs::write(full.join("mine.txt"), "x").unwrap();
    assert!(
        restore_backup(&report.path, &full, None)
            .unwrap_err()
            .to_string()
            .contains("not empty")
    );
    assert_eq!(fs::read_to_string(full.join("mine.txt")).unwrap(), "x");
    let empty = base.join("empty");
    fs::create_dir_all(&empty).unwrap();
    restore_backup(&report.path, &empty, None).unwrap();

    let junk = base.join("junk.tar");
    fs::write(&junk, b"this is not an archive at all").unwrap();
    assert!(read_manifest(&junk).is_err());
    assert!(restore_backup(&junk, &base.join("x"), None).is_err());
    assert!(!base.join("x").exists(), "nothing is left behind");

    let evil = base.join("evil.tar");
    let mut w = Vec::new();
    let manifest = "format = 1\ncreated_ms = 1\napp_version = \"x\"\nvault_name = \"v\"\nfiles = 1\nbytes = 1\nhas_settings = false\nhas_keys = false\n";
    tar_bytes(&mut w, "manifest.toml", manifest.as_bytes(), 0).unwrap();
    tar_bytes(&mut w, "database/index.sqlite", b"x", 0).unwrap();
    tar_bytes(&mut w, "vault/../escape.txt", b"x", 0).unwrap();
    tar_finish(&mut w).unwrap();
    fs::write(&evil, w).unwrap();
    assert!(
        restore_backup(&evil, &base.join("y"), None)
            .unwrap_err()
            .to_string()
            .contains("unsafe path")
    );
    assert!(!base.join("escape.txt").exists() && !base.join("y").exists());
    let _ = fs::remove_dir_all(&base);
}

#[test]
pub(super) fn the_archive_is_a_plain_tar_that_other_tools_can_list() {
    let base = scratch("tar");
    let vault = make_vault(&base);
    let (session, _) = open_vault(vault.to_str().unwrap()).unwrap();
    let report = create_backup(&session, &base.join("b"), opts(None, false)).unwrap();
    let out = std::process::Command::new("tar")
        .arg("-tf")
        .arg(&report.path)
        .output();
    if let Some(out) = out.ok().filter(|o| o.status.success()) {
        let listing = String::from_utf8_lossy(&out.stdout).into_owned();
        for name in [
            "manifest.toml",
            "database/index.sqlite",
            "vault/deck/c1.md",
            "vault/assets/p.png",
        ] {
            assert!(listing.lines().any(|l| l == name), "{name} in {listing}");
        }
    }
    let _ = fs::remove_dir_all(&base);
}

#[test]
pub(super) fn long_paths_survive_the_prefix_split() {
    let base = scratch("long");
    let vault = make_vault(&base);
    let deep = vault.join("a".repeat(60)).join("b".repeat(60));
    fs::create_dir_all(&deep).unwrap();
    fs::write(deep.join("note.md"), "x").unwrap();
    let (session, _) = open_vault(vault.to_str().unwrap()).unwrap();
    let report = create_backup(&session, &base.join("b"), opts(None, false)).unwrap();
    restore_backup(&report.path, &base.join("r"), None).unwrap();
    assert!(
        base.join("r")
            .join("a".repeat(60))
            .join("b".repeat(60))
            .join("note.md")
            .is_file()
    );
    let _ = fs::remove_dir_all(&base);
}
