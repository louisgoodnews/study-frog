#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The glossary importer example script (STORY-0134), run with the real binary on a scratch vault.
#![cfg(unix)]

mod bin_common;
mod examples_support;

use examples_support::{example, script, setup};

#[test]
fn the_glossary_importer_adds_new_terms_once() {
    let Some((home, v)) = setup("ex-gloss") else {
        return;
    };
    let glossary = example("glossary.txt");
    let (code, out, err) = script(
        &home,
        &[
            "run",
            &example("import_glossary.py"),
            "--",
            &glossary,
            "--stack",
            "fr",
        ],
    );
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("3 card(s) created, 0 already there"), "{out}");
    assert!(err.contains("line 5: no term and definition"), "{err}");
    let (_, out, _) = script(
        &home,
        &[
            "run",
            &example("import_glossary.py"),
            "--",
            &glossary,
            "--stack",
            "fr",
        ],
    );
    assert!(
        out.contains("0 card(s) created, 3 already there"),
        "a second run adds nothing: {out}"
    );
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&v);
}
