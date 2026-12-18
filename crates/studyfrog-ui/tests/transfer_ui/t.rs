use super::*;

pub(super) fn t(m: TransferMsg) -> Msg {
    Msg::Library(LibraryMsg::Transfer(m))
}

pub(super) fn scratch(label: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("studyfrog-transfer-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
pub(super) fn the_dialog_opens_from_the_stack_page_the_create_dialog_and_settings() {
    let (_v, mut model, mut worker) = opened("transfer-open");
    send(
        &mut model,
        &mut worker,
        Msg::Vault(MsgVault::Navigate(Screen::Library)),
    );
    send(
        &mut model,
        &mut worker,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french".into()))),
    );
    let mut h = harness(model);
    h.run_steps(4);
    h.get_by_label("More actions").click();
    h.run_steps(4);
    h.get_by_label("Export…").click();
    h.run_steps(4);
    assert!(matches!(h.state().0.state.modal, Some(Modal::Transfer)));
    let s = &h.state().0.state.transfer;
    assert_eq!((s.tab, s.scope.as_deref()), (Tab::Export, Some("french")));
    assert_all_named(&h, "export tab");

    let (_v2, mut m2, mut w2) = opened("transfer-open2");
    send(&mut m2, &mut w2, Msg::Modal(ModalMsg::OpenCreate));
    let mut h = harness(m2);
    h.run_steps(8);
    h.get_by_label("More").click();
    h.run_steps(4);
    h.get_by_label("Import…").click();
    h.run_steps(4);
    assert!(matches!(h.state().0.state.modal, Some(Modal::Transfer)));
    assert_eq!(h.state().0.state.transfer.tab, Tab::Import);
    assert_all_named(&h, "import tab");

    let (_v3, mut m3, mut w3) = opened("transfer-open3");
    m3.state.app.settings_tab = Some("data".into());
    send(
        &mut m3,
        &mut w3,
        Msg::Vault(MsgVault::Navigate(Screen::Settings)),
    );
    let mut h = harness(m3);
    h.run_steps(4);
    assert!(h.query_by_label("Export…").is_some() && h.query_by_label("Import…").is_some());
}
