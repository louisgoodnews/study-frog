use super::*;

#[test]
pub(super) fn pdf_export_dialog_options_preview_and_accessible_names() {
    let (_v, mut model, mut worker) = opened("pdf-export-options");
    send(
        &mut model,
        &mut worker,
        Msg::Vault(MsgVault::Navigate(Screen::Library)),
    );
    apply(
        &mut model,
        export_msg(PdfExportMsg::Open(ExportTarget::Stack("french".into()))),
    );

    let mut h = harness(model);
    h.run_steps(4);
    assert_all_named(&h, "pdf export options dialog");

    // Check all options widgets
    assert!(h.query_by_label("Page size: A4").is_some());
    assert!(h.query_by_label("Page size: US Letter").is_some());
    assert!(h.query_by_label("Margins: Normal 54 points").is_some());
    assert!(h.query_by_label("Margins: Narrow 36 points").is_some());
    assert!(h.query_by_label("Margins: Wide 72 points").is_some());
    assert!(h.query_by_label("Font size: 10 points").is_some());
    assert!(h.query_by_label("Include title page").is_some());
    assert!(h.query_by_label("Include table of contents").is_some());
    assert!(h.query_by_label("Include page numbers").is_some());
    assert!(
        h.query_by_label("Include card and question answers")
            .is_some()
    );
    assert!(h.query_by_label("Browse for destination file").is_some());
    assert!(h.query_by_label("Export PDF").is_some());
    assert!(h.query_by_label("Cancel PDF export").is_some());

    // Switch options
    h.get_by_label("Page size: US Letter").click();
    h.run_steps(2);
    if let Some(Modal::PdfExport(f)) = &h.state().0.state.modal {
        assert_eq!(f.options.page_size, PageSize::Letter);
    }

    h.get_by_label("Margins: Narrow 36 points").click();
    h.run_steps(2);
    if let Some(Modal::PdfExport(f)) = &h.state().0.state.modal {
        assert_eq!(f.options.margins, margins_narrow());
    }

    // Deliver preview
    let prev = PdfExportPreview {
        total_pages: 2,
        item_count: 5,
        title: "French Grammar".into(),
        warnings: Vec::new(),
        pages: vec![
            PreviewPage {
                page_number: 1,
                headings: vec!["French Grammar".into()],
                snippet: "Introduction to verbs".into(),
                pixels: None,
            },
            PreviewPage {
                page_number: 2,
                headings: vec!["Irregular Verbs".into()],
                snippet: "Avoir and Etre".into(),
                pixels: None,
            },
        ],
    };
    apply(
        &mut h.state_mut().0,
        export_msg(PdfExportMsg::PreviewReady(Ok(prev))),
    );
    h.run_steps(4);
    assert_all_named(&h, "pdf export dialog with preview");
    assert!(h.query_by_label("2 pages, 5 items").is_some());
}
