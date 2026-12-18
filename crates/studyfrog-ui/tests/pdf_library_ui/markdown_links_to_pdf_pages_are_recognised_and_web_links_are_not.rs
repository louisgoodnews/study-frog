use super::*;

#[test]
pub(super) fn markdown_links_to_pdf_pages_are_recognised_and_web_links_are_not() {
    use studyfrog_ui::pdf_link::pdf_target;
    assert_eq!(
        pdf_target("bio/a.pdf#page=3"),
        Some(("bio/a.pdf".to_owned(), 2))
    );
    assert_eq!(pdf_target("bio/a.PDF"), Some(("bio/a.PDF".to_owned(), 0)));
    assert_eq!(pdf_target("https://x.org/a.pdf#page=3"), None);
    assert_eq!(pdf_target("notes.md"), None);
}

#[test]
pub(super) fn the_home_page_lists_recent_pdfs() {
    let (_d, mut model, mut worker) = vault("home");
    let fx = apply(&mut model, Msg::Vault(MsgVault::Navigate(Screen::Home)));
    run_to_idle(&mut model, &mut worker, fx);
    let mut h = common::views::harness(model);
    h.run_steps(2);
    assert!(h.query_by_label_contains("(3 pages)").is_some());
}

#[test]
pub(super) fn a_pdf_link_in_a_note_opens_the_viewer_at_that_page() {
    use common::views::{harness, info, open_model};
    use studyfrog_core::uid::Uid;
    use studyfrog_service::document::LoadedDoc;
    let mut m = open_model();
    m.state.vault = Some(info());
    let doc = studyfrog_md::parse::parse_doc(
        "---\nid: 0000000000000000000000000A\nkind: note\ntitle: N\n---\nSee [the proof](bio/three.pdf#page=2).\n",
    )
    .unwrap();
    apply(
        &mut m,
        Msg::Editor(MsgEditor::DocumentLoaded(
            Uid(0xA),
            Ok(LoadedDoc {
                path: "s/n.md".into(),
                doc,
                hash: 1,
            }),
        )),
    );
    let mut h = harness(m);
    h.run_steps(2);
    // A note opens in Write; the link is in the preview below the text.
    h.get_by_label("Body: preview below").click();
    h.run_steps(2);
    h.get_by_label_contains("the proof").click();
    h.run_steps(2);
    let view = h.state().0.state.pdf.as_ref().unwrap().clone();
    assert_eq!((view.path.as_str(), view.page), ("bio/three.pdf", 1));
}
