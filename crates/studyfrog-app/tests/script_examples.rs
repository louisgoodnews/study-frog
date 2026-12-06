#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The health check and the export example scripts (STORY-0134), each run with the real binary on a
//! scratch vault. The glossary importer and the sample tagger are in the other `script_examples_*` files.
#![cfg(unix)]

mod bin_common;
mod examples_support;

use bin_common::dir;
use examples_support::{example, script, setup};

#[test]
fn the_health_check_reports_and_can_save_its_note() {
    let Some((home, v)) = setup("ex-health") else {
        return;
    };
    let (code, out, err) = script(
        &home,
        &["run", &example("health_check.py"), "--access", "read"],
    );
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(
        out.contains("items: 1 cards, 0 questions, 0 notes"),
        "{out}"
    );
    assert!(
        out.contains("never rehearsed: 1") && out.contains("empty stacks: none"),
        "{out}"
    );
    let (code, out, err) = script(
        &home,
        &["run", &example("health_check.py"), "--", "--note", "fr"],
    );
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(
        std::fs::read_dir(v.join("fr")).unwrap().count(),
        3,
        "the report was saved as a note"
    );
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&v);
}

#[test]
fn the_export_writes_and_prunes() {
    let Some((home, v)) = setup("ex-export") else {
        return;
    };
    let backups = dir("ex-backups");
    for _ in 0..2 {
        let (code, out, err) = script(
            &home,
            &[
                "run",
                &example("export_vault.py"),
                "--",
                backups.to_str().unwrap(),
                "--keep",
                "1",
            ],
        );
        assert_eq!(code, Some(0), "{out}{err}");
        assert!(out.contains("exported: studyfrog"), "{out}");
    }
    assert_eq!(
        std::fs::read_dir(&backups).unwrap().count(),
        1,
        "older exports are pruned"
    );
    for p in [&home, &v, &backups] {
        let _ = std::fs::remove_dir_all(p);
    }
}
