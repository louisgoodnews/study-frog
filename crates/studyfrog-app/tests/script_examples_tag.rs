#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The sample `scripts.toml` and the event-bound tagger example (STORY-0134) on a headless instance.
#![cfg(unix)]

mod bin_common;
mod examples_support;

use bin_common::*;
use examples_support::{examples, has_python, home_for, script};

#[test]
fn the_sample_configuration_is_valid_and_the_tagger_tags_a_new_item() {
    if !has_python() {
        eprintln!("SKIPPED: python3 is not installed");
        return;
    }
    let v = dir("ex-tag-vault");
    vault(&v);
    let home = home_for("ex-tag-home", &v);
    std::fs::create_dir_all(home.join("scripts")).unwrap();
    std::fs::copy(
        examples().join("scripts.toml"),
        home.join("scripts/scripts.toml"),
    )
    .unwrap();
    let (code, out, _) = script(&home, &["list"]);
    assert_eq!(code, Some(0), "the sample has no errors: {out}");
    assert!(
        out.contains("tag-new: tag_new_cards.py [on item_created; write; 60 s]"),
        "{out}"
    );
    std::fs::write(
        home.join("scripts/scripts.toml"),
        "[[job]]\nname = \"tag-new\"\nscript = \"tag_new_cards.py\"\non = [\"item_created\"]\naccess = \"write\"\n",
    )
    .unwrap();
    std::fs::copy(
        examples().join("tag_new_cards.py"),
        home.join("scripts/tag_new_cards.py"),
    )
    .unwrap();
    let mut server = headless(&home, &v, &[]);
    let mut stdin = server.stdin.take().unwrap();
    writeln!(
        stdin,
        "item create card Maus --text mouse --answer Maus --tags animals --stack fr"
    )
    .unwrap();
    let card = v.join("fr/maus.md");
    let mut text = String::new();
    for _ in 0..200 {
        text = std::fs::read_to_string(&card).unwrap_or_default();
        if text.contains("added-") {
            break;
        }
        pause(100);
    }
    assert!(
        text.contains("animals") && text.contains("added-"),
        "{text}"
    );
    drop(stdin);
    assert!(server.wait().unwrap().success());
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&v);
}
