use super::*;

pub(super) static PICKED: Mutex<Option<PathBuf>> = Mutex::new(None);

pub(super) fn picker(_: &[&str]) -> Option<PathBuf> {
    PICKED.lock().unwrap().clone()
}

pub(super) fn vault(label: &str) -> (common::TempDir, Model, Worker) {
    let dir = temp_dir(label);
    fs::create_dir_all(dir.path.join("bio")).unwrap();
    fs::write(
        dir.path.join("bio/_stack.md"),
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: Bio\n---\n",
    )
    .unwrap();
    fs::write(dir.path.join("bio/three.pdf"), pdfmake::three()).unwrap();
    let mut model = Model::default();
    let mut worker = worker_new(None);
    worker.file_picker = Some(picker);
    run_to_idle(
        &mut model,
        &mut worker,
        vec![Effect::Vault(EffectVault::OpenVault(
            dir.path.display().to_string(),
        ))],
    );
    studyfrog_service::pdfs::index_pdfs_fully(worker.session.as_mut().unwrap(), NOW_NS).unwrap();
    (dir, model, worker)
}

pub(super) fn lib(model: &mut Model, worker: &mut Worker, m: LibraryMsg) {
    let fx = apply(model, Msg::Pdf(PdfMsg::Library(m)));
    run_to_idle(model, worker, fx);
}

#[test]
pub(super) fn the_library_lists_pdfs_adds_one_by_the_file_dialog_and_renames_with_rewriting() {
    let (dir, mut model, mut worker) = vault("lib");
    lib(&mut model, &mut worker, LibraryMsg::Load);
    assert_eq!(model.state.pdf_library.rows.len(), 1);
    lib(&mut model, &mut worker, LibraryMsg::AddTo(String::new()));
    assert!(
        model
            .state
            .notice
            .as_ref()
            .unwrap()
            .text
            .contains("Open a stack first")
    );
    let outside = dir
        .path
        .join("..")
        .join(format!("studyfrog-pick-{}.pdf", std::process::id()));
    fs::write(&outside, pdfmake::three()).unwrap();
    *PICKED.lock().unwrap() = Some(outside.clone());
    lib(&mut model, &mut worker, LibraryMsg::AddTo("bio".into()));
    assert_eq!(model.state.pdf_library.rows.len(), 2);
    assert!(
        model
            .state
            .notice
            .as_ref()
            .unwrap()
            .text
            .starts_with("Added bio/studyfrog-pick-")
    );
    *PICKED.lock().unwrap() = None;
    lib(&mut model, &mut worker, LibraryMsg::AddTo("bio".into()));
    assert_eq!(
        model.state.pdf_library.rows.len(),
        2,
        "cancelling adds nothing"
    );
    lib(
        &mut model,
        &mut worker,
        LibraryMsg::StartRename("bio/three.pdf".into()),
    );
    lib(
        &mut model,
        &mut worker,
        LibraryMsg::RenameEdit("lecture.pdf".into()),
    );
    lib(&mut model, &mut worker, LibraryMsg::DoRename);
    assert!(dir.path.join("bio/lecture.pdf").is_file() && !dir.path.join("bio/three.pdf").exists());
    assert!(model.state.pdf_library.rename.is_none());
    assert!(
        model
            .state
            .pdf_library
            .rows
            .iter()
            .any(|r| r.path == "bio/lecture.pdf")
    );
    let _ = fs::remove_file(outside);
}

#[test]
pub(super) fn the_stack_page_shows_its_pdfs_with_page_counts_and_the_home_page_lists_them() {
    let (_d, mut model, mut worker) = vault("views");
    lib(&mut model, &mut worker, LibraryMsg::Load);
    apply(&mut model, Msg::Vault(MsgVault::Navigate(Screen::Library)));
    apply(
        &mut model,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("bio".into()))),
    );
    model.state.app.stack_tabs = vec!["bio:list".into()];
    let mut h = common::views::harness(model);
    h.run_steps(2);
    assert!(h.query_by_label("Add PDF ...").is_some());
    assert!(h.query_by_label_contains("(3 pages)").is_some());
    common::scroll::wheel_down(&mut h, -400.0);
    h.get_by_label_contains("(3 pages)").click();
    h.run_steps(2);
    assert_eq!(
        h.state().0.state.pdf.as_ref().unwrap().path,
        "bio/three.pdf"
    );
}

#[test]
pub(super) fn the_create_dialog_offers_adding_a_pdf() {
    let (_d, mut model, _w) = vault("dialog");
    apply(
        &mut model,
        Msg::Modal(studyfrog_ui::modal::ModalMsg::OpenCreate),
    );
    let mut h = common::views::harness(model);
    h.run_steps(8);
    h.get_by_label("More").click();
    h.run_steps(8);
    assert!(h.query_by_label("Add PDF ...").is_some());
}
