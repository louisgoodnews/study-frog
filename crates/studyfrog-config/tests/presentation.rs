#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Deck presentation in `_stack.toml`: the default, the round trip through the file, and the rule that no code
//! path assigns a learner type (STORY-0258).

use std::fs;
use std::path::{Path, PathBuf};

use studyfrog_config::stack::{parse_stack_settings, render_stack_settings};
use studyfrog_core::presentation::{Presentation, presentation_or_default};
use studyfrog_core::settings::StackSettings;

#[test]
fn a_deck_with_no_stored_choice_is_text_first() {
    let s = parse_stack_settings("").unwrap();
    assert_eq!(s.presentation, None, "nothing stored");
    assert_eq!(
        presentation_or_default(s.presentation),
        Presentation::TextFirst,
        "the default is the behaviour before the choice existed"
    );
    let other = parse_stack_settings("daily_new_limit = 5\n").unwrap();
    assert_eq!(other.presentation, None, "other keys do not set it");
}

#[test]
fn the_choice_round_trips_through_the_file() {
    for p in [Presentation::TextFirst, Presentation::TextDiagram] {
        let s = StackSettings {
            presentation: Some(p),
            ..StackSettings::default()
        };
        let text = render_stack_settings(&s);
        assert!(text.contains("presentation = \""), "written as a key");
        assert_eq!(parse_stack_settings(&text).unwrap(), s, "read back equal");
    }
}

#[test]
fn an_unknown_presentation_is_an_error_at_its_line() {
    let err = parse_stack_settings("\npresentation = \"audio\"\n").unwrap_err();
    let message = err.to_string();
    assert!(message.contains("presentation"), "names the key: {message}");
}

/// Files that name the presentation choice and must not mention learners. Relative to `crates/`.
const PRESENTATION_FILES: [&str; 8] = [
    "studyfrog-core/src/presentation.rs",
    "studyfrog-config/src/stack.rs",
    "studyfrog-config/src/values.rs",
    "studyfrog-service/src/stack_presentation.rs",
    "studyfrog-ui/src/stack_view_ui/presentation.rs",
    "studyfrog-ui/src/view/stack_view/more/mod.rs",
    "studyfrog-ui/src/view/stack_view/more/move_menu.rs",
    "studyfrog-ui/src/view/stack_view/more/choices.rs",
];

/// The `crates/` folder, read at run time. A test binary built in another checkout keeps that checkout's
/// compile-time path, so the run-time variable comes first.
fn crates_root() -> PathBuf {
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR")
        .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from);
    manifest.join("..")
}

/// Runs before the scan: the folder and every listed file must exist, so a stale build fails with the path named.
#[test]
fn the_scan_inputs_exist_before_the_scan() {
    let crates = crates_root();
    assert!(
        crates.is_dir(),
        "the crates folder is missing: {} (rebuild with `cargo clean -p studyfrog-config`)",
        crates.display()
    );
    for rel in PRESENTATION_FILES {
        let path = crates.join(rel);
        assert!(
            path.is_file(),
            "{} is missing: rename or move the file, then update PRESENTATION_FILES",
            path.display()
        );
    }
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Weak check by design: a text scan of the sources for learner-type names. It catches a new label or field
/// named after a learner type; it cannot see a logic path that infers one from other data. Review covers that.
#[test]
fn no_source_names_a_learner_type_and_the_presentation_files_never_mention_learners() {
    let crates = crates_root();
    let mut files = Vec::new();
    for krate in fs::read_dir(&crates).unwrap().flatten() {
        let src = krate.path().join("src");
        if src.is_dir() {
            rust_files(&src, &mut files);
        }
    }
    assert!(files.len() > 50, "the scan found the workspace sources");
    let banned = [
        "LearnerType",
        "learner_type",
        "LearningStyle",
        "learning_style",
    ];
    for path in &files {
        let text = fs::read_to_string(path).unwrap();
        for word in banned {
            assert!(!text.contains(word), "{} names {word}", path.display());
        }
    }
    for rel in PRESENTATION_FILES {
        let text = fs::read_to_string(crates.join(rel)).unwrap();
        assert!(!text.contains("learner"), "{rel} mentions a learner");
    }
}
