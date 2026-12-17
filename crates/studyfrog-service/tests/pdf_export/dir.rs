use super::*;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn pdf_text(bytes: Vec<u8>) -> String {
    let pages = pdf_all_text(&Arc::new(bytes)).unwrap();
    pages
        .into_iter()
        .map(|p| p.text)
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn test_vault(label: &str) -> (Dir, VaultSession) {
    let dir =
        std::env::temp_dir().join(format!("studyfrog-pdf-test-{label}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

pub(super) fn write_file(dir: &Path, rel: &str, content: &str) {
    let file = dir.join(rel);
    if let Some(p) = file.parent() {
        fs::create_dir_all(p).unwrap();
    }
    fs::write(&file, content).unwrap();
}

#[test]
pub(super) fn export_single_note_inside_and_outside_vault() {
    let (d, mut s) = test_vault("single_note");
    let uid = parse_ulid("00000000000000000000000001").unwrap();
    let md = "---\nid: 00000000000000000000000001\nkind: note\ntitle: Cellular Biology\n---\n# Cellular Biology\n\nMitochondria produce ATP for cellular work.\n";
    write_file(&d.0, "biology.md", md);
    reindex(&mut s.conn, &s.root).unwrap();

    let inside_path = d.0.join("exported_note.pdf");
    let opts = default_pdf_export_options();
    let outcome = export_pdf(&s, &ExportTarget::SingleItem(uid), &opts, &inside_path).unwrap();
    assert_eq!(outcome.item_count, 1);
    assert!(inside_path.exists());

    let pdf_bytes = fs::read(&inside_path).unwrap();
    assert!(pdf_bytes.starts_with(b"%PDF"));
    let extracted = pdf_text(pdf_bytes);
    assert!(extracted.contains("Cellular Biology"));
    assert!(extracted.contains("Mitochondria produce ATP"));

    let out_dir = std::env::temp_dir().join(format!("studyfrog-outside-{}", std::process::id()));
    let _out_guard = Dir(out_dir.clone());
    let outside_path = out_dir.join("outside_note.pdf");
    let out_res = export_pdf(&s, &ExportTarget::SingleItem(uid), &opts, &outside_path).unwrap();
    assert!(outside_path.exists());
    assert!(out_res.bytes_written > 100);
}

#[test]
pub(super) fn export_card_and_question_with_and_without_answers() {
    let (d, mut s) = test_vault("cards_q");
    let card_uid = parse_ulid("00000000000000000000000002").unwrap();
    let card_md = "---\nid: 00000000000000000000000002\nkind: card\ntitle: French Greeting\n---\nWhat is hello in French?\n???\nBonjour!\n";
    write_file(&d.0, "french.md", card_md);

    let q_uid = parse_ulid("00000000000000000000000003").unwrap();
    let q_md = "---\nid: 00000000000000000000000003\nkind: question\ntitle: Speed of Light\n---\nWhat is c in a vacuum?\n???\nApproximately 300 000 km/s.\n";
    write_file(&d.0, "physics.md", q_md);
    reindex(&mut s.conn, &s.root).unwrap();

    let mut opts_with_answers = default_pdf_export_options();
    opts_with_answers.show_answers = true;
    let path_with = d.0.join("with_answers.pdf");
    export_pdf(
        &s,
        &ExportTarget::Selection(vec![card_uid, q_uid]),
        &opts_with_answers,
        &path_with,
    )
    .unwrap();
    let text_with = pdf_text(fs::read(&path_with).unwrap());
    assert!(text_with.contains("Bonjour!"));
    assert!(text_with.contains("300 000 km/s"));

    let mut opts_no_answers = default_pdf_export_options();
    opts_no_answers.show_answers = false;
    let path_without = d.0.join("no_answers.pdf");
    export_pdf(
        &s,
        &ExportTarget::Selection(vec![card_uid, q_uid]),
        &opts_no_answers,
        &path_without,
    )
    .unwrap();
    let text_without = pdf_text(fs::read(&path_without).unwrap());
    assert!(text_without.contains("What is hello in French?"));
    assert!(text_without.contains("What is c in a vacuum?"));
    assert!(!text_without.contains("Bonjour!"));
    assert!(!text_without.contains("300 000 km/s"));
}
