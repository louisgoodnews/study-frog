use super::*;

#[test]
pub(super) fn pdf_pages_come_with_their_text_and_nothing_anywhere_changes() {
    let vault = sample_vault("mcp-pdf");
    std::fs::write(vault.path.join("french/three.pdf"), pdfmake::three()).unwrap();
    let mut c = ctx(&vault.path);
    studyfrog_service::pdfs::index_pdfs_fully(&mut c.session, i64::MAX / 2).unwrap();
    with_schedule(&c);
    let (files, rows) = (markdown_files(&vault.path), index_rows(&c));
    let p = McpPolicy::default();
    let pages = call(
        &mut c,
        p,
        "pdf_read_pages",
        json!({"path": "french/three.pdf", "first_page": 2, "last_page": 9}),
    );
    let list = pages["pages"].as_array().unwrap();
    assert_eq!(list.len(), 2, "pages 2 and 3 of 3");
    assert!(list[0]["text"].as_str().unwrap().contains("Beta"));
    let missing = call(&mut c, p, "pdf_read_pages", json!({"path": "nope.pdf"}));
    assert!(missing.as_str().unwrap().contains("not a PDF"));
    for tool in [
        "vault_get_due_queue",
        "analytics_get_report",
        "forecast_simulate_workload",
    ] {
        call(&mut c, p, tool, json!({}));
    }
    for uri in [
        "studyfrog://reports/familiarity",
        "studyfrog://reports/runs",
        "studyfrog://diary/2026-11-07",
        "studyfrog://stacks/French",
    ] {
        read(&mut c, uri);
    }
    read(
        &mut c,
        &format!("studyfrog://items/{}", format_ulid(Uid(10))),
    );
    assert_eq!(markdown_files(&vault.path), files);
    assert_eq!(index_rows(&c), rows, "no row of the index changed");
}
