use super::*;

#[test]
pub(super) fn test_export_complete_documentation_example_and_verify_all_elements() {
    let example_path = source_example_path();
    assert!(
        example_path.is_file(),
        "example file must exist at {example_path:?}"
    );

    let example_content = fs::read_to_string(&example_path).unwrap();
    let (temp_dir, mut session) = create_temp_vault("docs_example");

    write_file(&temp_dir.0, "complete-note.md", example_content.as_bytes());
    let target_uid = parse_ulid("01HZY000000000000000000001").unwrap();

    let cognitive_md = "---\nid: 01HZY000000000000000000002\nkind: note\ntitle: Cognitive Architecture Overview\n---\n# Cognitive Architecture Overview\n";
    write_file(&temp_dir.0, "cognitive.md", cognitive_md.as_bytes());
    write_file(
        &temp_dir.0,
        "assets/cellular_biology_overview.png",
        b"fake_png",
    );

    reindex(&mut session.conn, &session.root).unwrap();

    let output_pdf = temp_dir.0.join("exported_showcase.pdf");
    let mut opts = default_pdf_export_options();
    opts.table_of_contents = true;
    opts.title_page = true;

    let result = export_pdf(
        &session,
        &ExportTarget::SingleItem(target_uid),
        &opts,
        &output_pdf,
    )
    .unwrap();
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let dest = root.join("../../target/complete-note-export.pdf");
    let _ = fs::copy(&output_pdf, dest);

    assert_eq!(result.item_count, 1);
    assert!(output_pdf.exists());
    assert!(result.bytes_written > 1000);

    let pdf_bytes = fs::read(&output_pdf).unwrap();
    assert!(pdf_bytes.starts_with(b"%PDF"));

    let extracted = extract_full_text(&pdf_bytes);
    verify_headings(&extracted);
    verify_styles_and_lists(&extracted);
    verify_content_blocks(&extracted);
    verify_outlines(&pdf_bytes);
}
