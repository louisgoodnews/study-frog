use super::*;

#[test]
pub(super) fn another_pdf_is_appended_and_a_missing_file_dialog_is_reported() {
    let (dir, mut model, mut worker) = viewer("merge");
    let other = dir.path.join("other.pdf");
    fs::write(&other, pdfmake::make(&[vec![("Delta", 72.0, 700.0)]], None)).unwrap();
    arr(&mut model, &mut worker, ArrangeMsg::AddFile);
    assert!(
        model
            .state
            .notice
            .as_ref()
            .unwrap()
            .text
            .contains("no file dialog")
    );
    arr(
        &mut model,
        &mut worker,
        ArrangeMsg::FileAdded(Ok(Some((other.display().to_string(), 1)))),
    );
    assert_eq!(pages(&model).len(), 4);
    arr(&mut model, &mut worker, ArrangeMsg::Name("m.pdf".into()));
    arr(&mut model, &mut worker, ArrangeMsg::Save);
    let bytes = Arc::new(fs::read(dir.path.join("m.pdf")).unwrap());
    assert_eq!(pdf_page_text(&bytes, 3).unwrap().words[0].text, "Delta");
}

#[test]
pub(super) fn leaving_without_saving_writes_nothing() {
    let (dir, mut model, mut worker) = viewer("cancel");
    arr(&mut model, &mut worker, ArrangeMsg::Cancel);
    assert!(model.state.pdf.as_ref().unwrap().arrange.is_none());
    assert!(!dir.path.join("a-edited.pdf").exists());
}

#[test]
pub(super) fn a_page_is_taken_out_only_after_confirmation_and_undo_brings_it_back() {
    let (_d, mut model, mut worker) = viewer("confirm");
    arr(&mut model, &mut worker, ArrangeMsg::Select(1));
    arr(&mut model, &mut worker, ArrangeMsg::AskDelete);
    let a = model.state.pdf.as_ref().unwrap().arrange.as_ref().unwrap();
    assert!(a.confirm_delete);
    assert_eq!(pages(&model).len(), 3, "asking takes nothing out");
    arr(&mut model, &mut worker, ArrangeMsg::KeepPage);
    assert!(
        !model
            .state
            .pdf
            .as_ref()
            .unwrap()
            .arrange
            .as_ref()
            .unwrap()
            .confirm_delete
    );
    arr(&mut model, &mut worker, ArrangeMsg::AskDelete);
    arr(&mut model, &mut worker, ArrangeMsg::Delete);
    assert_eq!(pages(&model), [(0, 0), (2, 0)]);
    let a = model.state.pdf.as_ref().unwrap().arrange.as_ref().unwrap();
    assert!(!a.confirm_delete, "the question is answered");
    arr(&mut model, &mut worker, ArrangeMsg::Undo);
    assert_eq!(
        pages(&model),
        [(0, 0), (1, 0), (2, 0)],
        "undo keeps working"
    );
}
