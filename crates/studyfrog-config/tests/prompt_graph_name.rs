//! EPIC-095 slice 6: a saved prompt's name must be a file name on every platform. Pure; no file access.

use studyfrog_config::prompt_graph::{NAME_MAX, file_name_for, valid_name};

#[test]
fn ordinary_names_are_valid_and_give_a_file_name() {
    assert!(valid_name("Questions from notes"));
    assert_eq!(
        file_name_for("Questions from notes", "toml").as_deref(),
        Some("Questions from notes.toml")
    );
    assert_eq!(file_name_for("Notes", "md").as_deref(), Some("Notes.md"));
}

#[test]
fn names_a_file_cannot_hold_are_refused() {
    let names = [
        "", ".", "..", ".hidden", "end.", " lead", "trail ", "a/b", "a\\b", "a:b", "a*b", "a?b",
    ];
    for name in names
        .into_iter()
        .chain(["a\"b", "a<b", "a>b", "a|b", "tab\there"])
    {
        assert!(!valid_name(name), "{name:?}");
        assert_eq!(file_name_for(name, "toml"), None, "{name:?}");
    }
}

#[test]
fn the_length_limit_counts_characters() {
    assert!(valid_name(&"é".repeat(NAME_MAX)));
    assert!(!valid_name(&"é".repeat(NAME_MAX + 1)));
}
