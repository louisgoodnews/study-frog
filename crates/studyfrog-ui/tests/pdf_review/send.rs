use super::*;

pub(super) fn send(model: &mut Model, worker: &mut Worker, m: PdfMsg) {
    let fx = apply(model, Msg::Pdf(m));
    run_to_idle(model, worker, fx);
}

pub(super) fn notice(model: &Model) -> String {
    model
        .state
        .notice
        .as_ref()
        .map_or(String::new(), |n| n.text.clone())
}

/// Notes in the stack folder (the stack's own `_stack.md` does not count).
pub(super) fn notes_in(dir: &Path) -> usize {
    fs::read_dir(dir.join("bio"))
        .unwrap()
        .filter(|e| {
            e.as_ref().is_ok_and(|e| {
                e.path().extension().is_some_and(|x| x == "md")
                    && !e.file_name().to_string_lossy().starts_with('_')
            })
        })
        .count()
}

/// A vault with a stack Bio and three.pdf, the PDF open on page 2 (0-based 1) with one stroke on it.
pub(super) fn opened(label: &str) -> (common::TempDir, Model, Worker) {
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
    run_to_idle(
        &mut model,
        &mut worker,
        vec![Effect::Vault(EffectVault::OpenVault(
            dir.path.display().to_string(),
        ))],
    );
    send(
        &mut model,
        &mut worker,
        PdfMsg::Open("bio/three.pdf".into(), 1),
    );
    send(
        &mut model,
        &mut worker,
        PdfMsg::Ink(InkMsg::SetMode(InkMode::Write)),
    );
    for (x, y) in [(90.0, 170.0), (130.0, 120.0), (170.0, 170.0)] {
        send(&mut model, &mut worker, PdfMsg::Ink(InkMsg::Point(x, y)));
    }
    send(&mut model, &mut worker, PdfMsg::Ink(InkMsg::Finish));
    (dir, model, worker)
}

pub(super) fn strokes_on_page(model: &Model) -> usize {
    let view = model.state.pdf.as_ref().unwrap();
    view.ink.iter().filter(|s| s.page == view.page).count()
}

#[test]
pub(super) fn a_page_without_handwriting_says_so_and_opens_no_review() {
    let (_dir, mut model, mut worker) = opened("review-empty");
    send(&mut model, &mut worker, PdfMsg::GoTo(2));
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Open));
    assert!(
        notice(&model).contains("no handwriting to convert"),
        "{}",
        notice(&model)
    );
    assert!(model.state.pdf.as_ref().unwrap().review.is_none());
}

#[test]
pub(super) fn cancel_writes_nothing_and_leaves_the_strokes_unchanged() {
    let (dir, mut model, mut worker) = opened("review-cancel");
    let strokes_before = strokes_on_page(&model);
    let ink_before = fs::read(dir.path.join("bio/three.pdf.ink.toml")).ok();
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Open));
    send(
        &mut model,
        &mut worker,
        PdfMsg::Review(ReviewMsg::Text("Die Zelle teilt sich.".into())),
    );
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Cancel));
    assert!(model.state.pdf.as_ref().unwrap().review.is_none());
    assert_eq!(notes_in(&dir.path), 0);
    assert_eq!(strokes_on_page(&model), strokes_before);
    assert_eq!(
        fs::read(dir.path.join("bio/three.pdf.ink.toml")).ok(),
        ink_before
    );
}
