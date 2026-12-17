use super::*;

#[test]
pub(super) fn script_saving_to_vault_scripts_directory() {
    let temp_vault =
        std::env::temp_dir().join(format!("studyfrog_test_vault_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_vault);
    std::fs::create_dir_all(&temp_vault).unwrap();

    let mut state = sample_state();
    state.vault = Some(studyfrog_service::session::VaultInfo {
        root: temp_vault.display().to_string(),
        name: "TestVault".into(),
        overview: Default::default(),
        settings: vault_settings_default(),
        settings_error: None,
    });

    state.console.studio.tabs[0] = tab_new("cram.frog", "log_info(\"hello vault\")", None);
    apply_studio_msg(&mut state, ConsoleMsg::StudioSaveScript(None));

    let expected_file = temp_vault
        .join(".studyfrog")
        .join("scripts")
        .join("cram.frog");
    assert!(
        expected_file.is_file(),
        "expected script file at {}",
        expected_file.display()
    );
    assert_eq!(
        std::fs::read_to_string(&expected_file).unwrap(),
        "log_info(\"hello vault\")"
    );

    let _ = std::fs::remove_dir_all(&temp_vault);
}
