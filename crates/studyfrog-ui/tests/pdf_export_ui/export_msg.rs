use super::*;

pub(super) fn export_msg(m: PdfExportMsg) -> Msg {
    Msg::Pdf(PdfMsg::Export(m))
}

#[test]
pub(super) fn pdf_export_offered_on_stack_page_and_export_screen() {
    let (_v, mut model, mut worker) = opened("pdf-export-open");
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

    // 1. Offered on the stack page under "More actions"
    let mut h = harness(model);
    h.run_steps(4);
    h.get_by_label("More actions").click();
    h.run_steps(4);
    assert!(h.query_by_label("Export to PDF…").is_some());
    h.get_by_label("Export to PDF…").click();
    h.run_steps(4);

    let state = &h.state().0.state;
    assert!(matches!(state.modal, Some(Modal::PdfExport(_))));
    if let Some(Modal::PdfExport(form)) = &state.modal {
        assert_eq!(form.target, ExportTarget::Stack("french".into()));
    }
    assert_all_named(&h, "pdf export dialog from stack");

    // 2. Offered in the Export screen (Transfer dialog)
    let (_v2, mut m2, mut w2) = opened("pdf-export-screen");
    let open_xfer = studyfrog_ui::transfer_ui::TransferMsg::Open(
        studyfrog_ui::transfer_ui::Tab::Export,
        Some("french".into()),
    );
    send(
        &mut m2,
        &mut w2,
        Msg::Library(studyfrog_ui::library_ui::LibraryMsg::Transfer(open_xfer)),
    );
    let mut h2 = harness(m2);
    h2.run_steps(4);
    assert!(h2.query_by_label("Export to PDF…").is_some());
    h2.get_by_label("Export to PDF…").click();
    h2.run_steps(4);

    assert!(matches!(
        h2.state().0.state.modal,
        Some(Modal::PdfExport(_))
    ));
}

#[test]
pub(super) fn pdf_export_offered_on_bulk_bar_and_item_page() {
    let (_v, mut model, mut worker) = opened("pdf-export-bulk");
    send(
        &mut model,
        &mut worker,
        Msg::Vault(MsgVault::Navigate(Screen::Library)),
    );
    send(
        &mut model,
        &mut worker,
        Msg::Browse(MsgBrowse::Select(Selection::Nothing)),
    );

    // 1. Offered on bulk bar when items are selected
    let uids = model
        .state
        .library
        .items
        .iter()
        .map(|i| i.uid)
        .collect::<Vec<_>>();
    model.state.library.selected = uids.iter().copied().collect();
    let mut h = harness(model);
    h.run_steps(4);
    assert!(h.query_by_label("Export to PDF…").is_some());
    h.get_by_label("Export to PDF…").click();
    h.run_steps(4);

    if let Some(Modal::PdfExport(form)) = &h.state().0.state.modal {
        assert_eq!(form.target, ExportTarget::Selection(uids));
    } else {
        panic!("expected PdfExport modal");
    }

    // 2. Offered on item page toolbar under "More actions"
    let (_v2, mut m2, mut w2) = opened("pdf-export-item");
    send(
        &mut m2,
        &mut w2,
        Msg::Vault(MsgVault::Navigate(Screen::Library)),
    );
    let item_uid = m2.state.library.items[0].uid;
    send(&mut m2, &mut w2, Msg::Browse(MsgBrowse::OpenItem(item_uid)));
    let mut h2 = harness(m2);
    h2.run_steps(4);
    h2.get_by_label("More actions").click();
    h2.run_steps(4);
    assert!(h2.query_by_label("Export to PDF…").is_some());
    h2.get_by_label("Export to PDF…").click();
    h2.run_steps(4);

    if let Some(Modal::PdfExport(form)) = &h2.state().0.state.modal {
        assert_eq!(form.target, ExportTarget::SingleItem(item_uid));
    } else {
        panic!("expected PdfExport modal on item page");
    }
}
