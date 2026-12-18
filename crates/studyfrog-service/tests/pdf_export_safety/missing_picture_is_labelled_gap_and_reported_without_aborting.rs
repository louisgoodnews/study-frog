use super::*;

#[test]
pub(super) fn missing_picture_is_labelled_gap_and_reported_without_aborting() {
    let (d, mut s) = test_vault("missing_img");
    let uid = parse_ulid("00000000000000000000000040").unwrap();
    write_file(&d.0, "assets/existing.png", "dummy png bytes");
    let md = "---\nid: 00000000000000000000000040\nkind: note\ntitle: Photo Gallery\n---\n![Valid](assets/existing.png)\n\n![Missing diagram](assets/ghost.png)\n";
    write_file(&d.0, "gallery.md", md);
    reindex(&mut s.conn, &s.root).unwrap();

    let dest = d.0.join("gallery.pdf");
    let outcome = export_pdf(
        &s,
        &ExportTarget::SingleItem(uid),
        &default_pdf_export_options(),
        &dest,
    )
    .unwrap();
    assert!(dest.exists());
    assert!(
        !outcome.warnings.is_empty(),
        "missing picture is reported in warnings"
    );
    assert!(outcome.warnings.iter().any(|w| w.contains("ghost.png")));

    let text = pdf_text(fs::read(&dest).unwrap());
    assert!(text.contains("[Missing picture: Missing diagram]"));
}

#[test]
pub(super) fn wikilinks_become_linked_item_title() {
    let (d, mut s) = test_vault("wikilinks");
    let note_a_uid = parse_ulid("00000000000000000000000051").unwrap();
    let note_b_uid = parse_ulid("00000000000000000000000052").unwrap();
    let _external_uid = parse_ulid("00000000000000000000000053").unwrap();

    write_file(
        &d.0,
        "note_a.md",
        "---\nid: 00000000000000000000000051\nkind: note\ntitle: Alpha Note\n---\nSee [[Beta Note]] and external [[Gamma Vault Note]].\n",
    );
    write_file(
        &d.0,
        "note_b.md",
        "---\nid: 00000000000000000000000052\nkind: note\ntitle: Beta Note\n---\nI am Beta.\n",
    );
    write_file(
        &d.0,
        "note_gamma.md",
        "---\nid: 00000000000000000000000053\nkind: note\ntitle: Gamma Vault Note\n---\nExternal note.\n",
    );
    reindex(&mut s.conn, &s.root).unwrap();

    let dest = d.0.join("wikilinks_test.pdf");
    let selection = ExportTarget::Selection(vec![note_a_uid, note_b_uid]);
    let outcome = export_pdf(&s, &selection, &default_pdf_export_options(), &dest).unwrap();
    assert_eq!(outcome.item_count, 2);

    let text = pdf_text(fs::read(&dest).unwrap());
    assert!(text.contains("Alpha Note"));
    assert!(text.contains("Beta Note"));
    assert!(text.contains("Gamma Vault Note"));

    let doc = lopdf::Document::load(&dest).unwrap();
    assert!(!doc.get_pages().is_empty());
}
