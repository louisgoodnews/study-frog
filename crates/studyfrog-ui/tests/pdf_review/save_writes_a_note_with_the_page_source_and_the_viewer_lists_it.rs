use super::*;

#[test]
pub(super) fn save_writes_a_note_with_the_page_source_and_the_viewer_lists_it() {
    let (dir, mut model, mut worker) = opened("review-save");
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Open));
    send(
        &mut model,
        &mut worker,
        PdfMsg::Review(ReviewMsg::Text(
            "Die Zelle teilt sich.\n\nCell division.".into(),
        )),
    );
    send(
        &mut model,
        &mut worker,
        PdfMsg::Extract(ExtractMsg::Folder("bio".into())),
    );
    assert_eq!(notes_in(&dir.path), 0, "nothing is written before Save");
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Save));
    assert!(model.state.pdf.as_ref().unwrap().review.is_none());
    assert_eq!(notes_in(&dir.path), 1);
    let note = fs::read_dir(dir.path.join("bio"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .find(|p| {
            p.extension().is_some_and(|x| x == "md") && !p.to_string_lossy().contains("_stack")
        })
        .unwrap();
    let text = fs::read_to_string(note).unwrap();
    assert!(text.contains("source: \"bio/three.pdf#page=2\""), "{text}");
    assert!(text.contains("Cell division."), "{text}");
    let listed = &model.state.pdf.as_ref().unwrap().sourced;
    assert!(
        listed.iter().any(|s| s.page == Some(1)),
        "the viewer lists the note on its page: {listed:?}"
    );
}

#[test]
pub(super) fn save_without_a_stack_or_text_is_refused() {
    let (dir, mut model, mut worker) = opened("review-refuse");
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Open));
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Save));
    assert!(
        notice(&model).contains("Choose the stack"),
        "{}",
        notice(&model)
    );
    send(
        &mut model,
        &mut worker,
        PdfMsg::Extract(ExtractMsg::Folder("bio".into())),
    );
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Save));
    assert!(
        notice(&model).contains("Type the text"),
        "{}",
        notice(&model)
    );
    assert_eq!(notes_in(&dir.path), 0);
}

#[test]
pub(super) fn a_failed_write_says_so_and_keeps_the_text_for_another_try() {
    let (dir, mut model, mut worker) = opened("review-fail");
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Open));
    send(
        &mut model,
        &mut worker,
        PdfMsg::Review(ReviewMsg::Text("Eine Zeile.".into())),
    );
    send(
        &mut model,
        &mut worker,
        PdfMsg::Extract(ExtractMsg::Folder("bio".into())),
    );
    // A directory where the note's temporary file goes makes the write fail for every user, root included.
    fs::create_dir_all(
        dir.path
            .join("bio/.handwriting-from-three-pdf-page-2.md.tmp"),
    )
    .unwrap();
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Save));
    assert!(
        notice(&model).contains("could not be saved"),
        "{}",
        notice(&model)
    );
    let review = model.state.pdf.as_ref().unwrap().review.clone().unwrap();
    assert_eq!((review.text.as_str(), review.busy), ("Eine Zeile.", false));
    assert_eq!(notes_in(&dir.path), 0);
}
