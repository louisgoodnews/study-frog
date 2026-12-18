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
        std::env::temp_dir().join(format!("studyfrog-pdf-safe-{label}-{}", std::process::id()));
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
pub(super) fn hostile_destination_paths_are_refused_leaving_no_files() {
    let (d, mut s) = test_vault("hostile_paths");
    let uid = parse_ulid("00000000000000000000000030").unwrap();
    write_file(
        &d.0,
        "doc.md",
        "---\nid: 00000000000000000000000030\nkind: note\ntitle: Doc\n---\nHello.\n",
    );
    reindex(&mut s.conn, &s.root).unwrap();

    let opts = default_pdf_export_options();
    let target = ExportTarget::SingleItem(uid);

    let not_pdf = d.0.join("bad.txt");
    assert!(export_pdf(&s, &target, &opts, &not_pdf).is_err());
    assert!(!not_pdf.exists());

    let null_byte = d.0.join("bad\0name.pdf");
    assert!(export_pdf(&s, &target, &opts, &null_byte).is_err());

    let reserved = d.0.join("nul.pdf");
    assert!(export_pdf(&s, &target, &opts, &reserved).is_err());

    let inside_index = d.0.join(".studyfrog").join("out.pdf");
    assert!(export_pdf(&s, &target, &opts, &inside_index).is_err());
    assert!(!inside_index.exists());
}

#[test]
pub(super) fn export_cancellation_and_progress_reporting() {
    let (d, mut s) = test_vault("cancel_prog");
    let uid1 = parse_ulid("00000000000000000000000031").unwrap();
    let uid2 = parse_ulid("00000000000000000000000032").unwrap();
    write_file(
        &d.0,
        "n1.md",
        "---\nid: 00000000000000000000000031\nkind: note\ntitle: Note 1\n---\nFirst\n",
    );
    write_file(
        &d.0,
        "n2.md",
        "---\nid: 00000000000000000000000032\nkind: note\ntitle: Note 2\n---\nSecond\n",
    );
    reindex(&mut s.conn, &s.root).unwrap();

    let target = ExportTarget::Selection(vec![uid1, uid2]);
    let opts = default_pdf_export_options();
    let dest = d.0.join("cancelled.pdf");

    let cancel = AtomicBool::new(true);
    let mut progress_calls = Vec::new();
    let err = execute_pdf_export(
        &s,
        &target,
        &opts,
        &dest,
        Some(&cancel),
        Some(&mut |p: ExportProgress| progress_calls.push(p)),
    )
    .unwrap_err();

    assert_eq!(err, PdfExportError::Cancelled);
    assert!(!dest.exists(), "failed or cancelled export leaves no file");

    cancel.store(false, Ordering::Relaxed);
    progress_calls.clear();
    let success = execute_pdf_export(
        &s,
        &target,
        &opts,
        &dest,
        Some(&cancel),
        Some(&mut |p: ExportProgress| progress_calls.push(p)),
    )
    .unwrap();

    assert!(dest.exists());
    assert_eq!(success.item_count, 2);
    assert!(!progress_calls.is_empty());
    assert_eq!(progress_calls.last().map(|p| p.current), Some(2));
}
