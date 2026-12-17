use super::*;

#[test]
pub(super) fn the_global_search_finds_pdf_pages_and_a_click_opens_them_at_that_page() {
    let (_d, mut model, mut worker) = open_with_pdf("global");
    studyfrog_service::pdfs::index_pdfs_fully(worker.session.as_mut().unwrap(), NOW_NS).unwrap();
    let fx = apply(
        &mut model,
        Msg::Chrome(studyfrog_ui::chrome::ChromeMsg::SearchEdited("beta".into())),
    );
    run_to_idle(&mut model, &mut worker, fx);
    let hit = model.state.chrome.pdf_results[0].clone();
    assert_eq!((hit.path.as_str(), hit.page), ("bio/three.pdf", Some(2)));
    send(
        &mut model,
        &mut worker,
        PdfMsg::Open(hit.path, hit.page.unwrap() - 1),
    );
    assert_eq!(model.state.pdf.as_ref().unwrap().page, 1);
}
