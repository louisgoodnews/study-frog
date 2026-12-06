#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Obsidian importer reads a folder on disk and hostile or empty folders are errors or safe (TASK-0220).

mod xfer_obsidian_common;

use xfer_obsidian_common::*;

use std::fs;

use studyfrog_service::create::IdSource;
use studyfrog_service::session::open_vault;
use studyfrog_service::xfer_import::{Policy, apply_import, counts, plan_import};
use studyfrog_service::xfer_obsidian::{from_entries, from_folder};

#[test]
fn a_folder_on_disk_imports_into_a_vault_with_its_pictures_and_kept_front_matter() {
    let src = std::env::temp_dir().join(format!("studyfrog-obs-src-{}", std::process::id()));
    let dst = std::env::temp_dir().join(format!("studyfrog-obs-dst-{}", std::process::id()));
    for d in [&src, &dst] {
        let _ = fs::remove_dir_all(d);
        fs::create_dir_all(d).unwrap();
    }
    for (p, bytes) in vault_files() {
        let f = src.join(&p);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, bytes).unwrap();
    }
    let b = from_folder(&src).unwrap();
    assert_eq!(b.items.len(), 3);
    let (mut s, _) = open_vault(dst.to_str().unwrap()).unwrap();
    let plan = plan_import(&s, &b, None).unwrap();
    assert_eq!(counts(&plan), (3, 0, 0));
    assert_eq!(plan.new_stacks, 3);
    let ids = IdSource {
        now_ms: 1_800_000_000_000,
        random: [5; 10],
    };
    let done = apply_import(&mut s, &b, None, (Policy::Skip, false), ids).unwrap();
    assert_eq!(done.created, 3, "{:?}", done.notes);
    assert!(dst.join("images/obsidian/cell.png").is_file());
    let note = fs::read_to_string(dst.join("Biology/cell-notes.md")).unwrap();
    assert!(
        note.contains("cssclass: wide")
            && note.contains("title: Cell notes")
            && note.contains("[[Mitosis]]"),
        "{note}"
    );
    let again = plan_import(&s, &b, None).unwrap();
    assert_eq!(
        counts(&again).0,
        3,
        "notes have no front and back, so they are not matched by their text"
    );
    for d in [&src, &dst] {
        let _ = fs::remove_dir_all(d);
    }
}

#[test]
fn hostile_and_empty_folders_are_errors_or_safe() {
    assert!(from_entries(&[]).is_err());
    assert!(from_entries(&[e("a.txt", "x")]).is_err());
    let b = from_entries(&[
        ("../../evil.md".to_owned(), b"x".to_vec()),
        ("/abs/path.md".to_owned(), b"x".to_vec()),
        ("bin.md".to_owned(), vec![0xff, 0xfe, 0xfd]),
        e(
            "deep/"
                .repeat(300)
                .trim_end_matches('/')
                .to_owned()
                .as_str(),
            "x",
        ),
        e("ok/Note.md", "---\nunterminated: yes\nbody"),
    ])
    .unwrap();
    assert!(
        b.stacks
            .iter()
            .all(|s| !s.folder.contains("..") && !s.folder.starts_with('/')),
        "{:?}",
        b.stacks
    );
    assert!(b.warnings.iter().any(|w| w.contains("not valid UTF-8")));
    assert!(from_folder(std::path::Path::new("/nonexistent-folder-xyz")).is_err());
}
