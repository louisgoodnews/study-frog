use super::*;

#[test]
pub(super) fn a_vault_without_references_behaves_exactly_as_the_folders_say() {
    let v = vault("plain", false);
    let (s, _) = open_vault(v.0.to_str().unwrap()).unwrap();
    assert_eq!(
        stack_summary(&s.conn, "a", UnixMs(NOW)).unwrap().types,
        [0, 2, 0]
    );
    assert_eq!(
        stack_summary(&s.conn, "b", UnixMs(NOW)).unwrap().types,
        [0, 0, 1]
    );
    assert_eq!(run_of(&s, &[2]), [Uid(0xC)]);
    assert_eq!(run_of(&s, &[1]).len(), 2);
    assert!(
        load_library_rows(&s, UnixMs(NOW))
            .unwrap()
            .iter()
            .all(|r| r.row.also_in.is_empty())
    );
}

#[test]
pub(super) fn json_and_csv_carry_the_references_and_a_scoped_export_keeps_only_those_in_scope() {
    let v = vault("export", true);
    let (s, _) = open_vault(v.0.to_str().unwrap()).unwrap();
    let all = export_bundle(&s, None, false).unwrap();
    let shared = all.items.iter().find(|i| i.title == "Shared").unwrap();
    assert_eq!(shared.also_in, ["b"]);
    let back = from_json(&to_json(&all, "2026-01-01T00:00:00Z")).unwrap();
    assert_eq!(
        back.items
            .iter()
            .find(|i| i.title == "Shared")
            .unwrap()
            .also_in,
        ["b"]
    );
    let csv = to_csv(&all);
    assert!(csv.lines().next().unwrap().ends_with(",also_in"), "{csv}");
    let read = studyfrog_service::xfer_csv::from_csv(&csv).unwrap();
    assert_eq!(
        read.items
            .iter()
            .find(|i| i.title == "Shared")
            .unwrap()
            .also_in,
        ["b"]
    );
    let only_a = export_bundle(&s, Some("a"), false).unwrap();
    assert!(
        only_a.items.iter().all(|i| i.also_in.is_empty()),
        "Beta is outside the export"
    );
    let plain = vault("export-plain", false);
    let (p, _) = open_vault(plain.0.to_str().unwrap()).unwrap();
    let csv = to_csv(&export_bundle(&p, None, false).unwrap());
    assert!(!csv.contains("also_in"), "no references, no extra column");
}

#[test]
pub(super) fn an_import_turns_also_in_into_referenced_by_and_creates_the_stack_it_names() {
    let from = vault("import-from", true);
    let (src, _) = open_vault(from.0.to_str().unwrap()).unwrap();
    let bundle = export_bundle(&src, None, false).unwrap();
    let into =
        std::env::temp_dir().join(format!("studyfrog-refs-import-into-{}", std::process::id()));
    let _ = fs::remove_dir_all(&into);
    fs::create_dir_all(&into).unwrap();
    let _guard = Dir(into.clone());
    let (mut dst, _) = open_vault(into.to_str().unwrap()).unwrap();
    let ids = IdSource {
        now_ms: 1_800_000_000_000,
        random: [5; 10],
    };
    let done = apply_import(&mut dst, &bundle, None, (Policy::Skip, false), ids).unwrap();
    assert_eq!(done.created, 3, "{:?}", done.notes);
    let rows = load_library_rows(&dst, UnixMs(NOW)).unwrap();
    let shared = rows.iter().find(|r| r.row.title == "Shared").unwrap();
    assert_eq!(shared.row.also_in, ["Beta"], "{:?}", done.notes);
    let text = fs::read_to_string(into.join(&shared.row.path)).unwrap();
    assert!(text.contains("referenced_by: ["), "{text}");
}
