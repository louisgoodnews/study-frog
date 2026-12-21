use super::*;

pub(super) fn tall(m: Model) -> egui_kittest::Harness<'static, common::views::App> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(eframe::egui::vec2(1000.0, 1600.0))
        .build_ui_state(
            |ui, (model, effects): &mut common::views::App| {
                effects.extend(studyfrog_ui::model::frame(model, ui))
            },
            (m, Vec::new()),
        )
}

pub(super) fn manifest() -> Manifest {
    Manifest {
        format: 1,
        created_ms: 1_800_000_000_000,
        app_version: "0.1.0".into(),
        vault_name: "notes".into(),
        files: 12,
        bytes: 4096,
        has_settings: true,
        has_keys: false,
    }
}

pub(super) fn model() -> Model {
    let mut m = open_model();
    m.state.screen = Screen::Settings;
    m.state.app.settings_tab = Some("data".into());
    m
}

#[test]
pub(super) fn the_buttons_ask_for_a_backup_and_a_chosen_backup_can_be_restored_or_dropped() {
    let mut m = model();
    assert!(
        apply(&mut m, Msg::Backup(BackupMsg::Restore)).is_empty(),
        "nothing chosen yet"
    );
    apply(&mut m, Msg::Backup(BackupMsg::IncludeKeys(true)));
    let fx = apply(&mut m, Msg::Backup(BackupMsg::Start));
    assert_eq!(
        fx,
        [Effect::Backup(EffectBackup::Backup { include_keys: true })]
    );
    assert!(
        apply(&mut m, Msg::Backup(BackupMsg::Start)).is_empty(),
        "one at a time"
    );
    apply(
        &mut m,
        Msg::Backup(BackupMsg::Done(Ok(Some("Saved x.tar".into())))),
    );
    assert!(!m.state.backup.busy && m.state.backup.last.as_deref() == Some("Saved x.tar"));
    apply(&mut m, Msg::Backup(BackupMsg::Done(Ok(None))));
    assert_eq!(
        m.state.backup.last.as_deref(),
        Some("Saved x.tar"),
        "a cancelled dialog changes nothing"
    );

    assert_eq!(
        apply(&mut m, Msg::Backup(BackupMsg::Choose)),
        [Effect::Backup(EffectBackup::ChooseBackup)]
    );
    apply(
        &mut m,
        Msg::Backup(BackupMsg::Chosen(Ok(Some(Chosen {
            path: "/b/x.tar".into(),
            manifest: manifest(),
        })))),
    );
    apply(&mut m, Msg::Backup(BackupMsg::RestoreSettings(true)));
    let fx = apply(&mut m, Msg::Backup(BackupMsg::Restore));
    assert_eq!(
        fx,
        [Effect::Backup(EffectBackup::Restore {
            archive: "/b/x.tar".into(),
            with_settings: true
        })]
    );
    let fx = apply(
        &mut m,
        Msg::Backup(BackupMsg::Restored(Ok(Some("/new/vault".into())))),
    );
    assert_eq!(
        fx,
        [Effect::Vault(EffectVault::OpenVault("/new/vault".into()))],
        "the restored vault is opened"
    );
    assert!(m.state.backup.chosen.is_none());
    apply(
        &mut m,
        Msg::Backup(BackupMsg::Restored(Err("disk full".into()))),
    );
    assert!(m.state.notice.as_ref().unwrap().text.contains("disk full") && !m.state.backup.busy);
}

#[test]
pub(super) fn the_section_shows_the_options_and_the_chosen_backup() {
    let mut m = model();
    apply(
        &mut m,
        Msg::Backup(BackupMsg::Chosen(Ok(Some(Chosen {
            path: "/b/x.tar".into(),
            manifest: manifest(),
        })))),
    );
    let mut h = tall(m);
    h.run_steps(2);
    for text in [
        "Backup and restore",
        "Back up now…",
        "Restore from a backup…",
        "Backup of notes from 2027-01-15",
        "Restore into a new folder…",
        "Cancel restore",
        "Also replace my settings with the ones in the backup",
    ] {
        assert!(h.query_all_by_label(text).count() >= 1, "missing {text}");
    }
    h.get_by_label("Cancel restore").click();
    h.run_steps(2);
    assert!(h.state().0.state.backup.chosen.is_none());
    assert_all_named(&h, "backup section");
}

pub(super) fn pick_folder() -> Option<PathBuf> {
    Some(std::env::temp_dir().join("studyfrog-ui-backup-dest"))
}
