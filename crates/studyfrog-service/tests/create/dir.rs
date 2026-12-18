use super::*;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn empty_vault(label: &str) -> Dir {
    let dir = std::env::temp_dir().join(format!("studyfrog-create-{label}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    Dir(dir)
}

pub(super) fn ids(n: u8) -> IdSource {
    IdSource {
        now_ms: 1_800_000_000_000 + u64::from(n),
        random: [n; 10],
    }
}

#[test]
pub(super) fn slugs_are_file_name_friendly() {
    assert_eq!(slug("French: Verbs & Tenses!"), "french-verbs-tenses");
    assert_eq!(slug("  Ünï cödé  "), "ünï-cödé");
    assert_eq!(slug("???"), "");
    assert_eq!(slug(&"a".repeat(100)).len(), 60);
    assert_eq!(
        default_card_title("\n\n  What is 2+2?\nmore"),
        "What is 2+2?"
    );
}

#[test]
pub(super) fn a_new_stack_and_card_appear_in_the_vault_and_are_valid_markdown() {
    let d = empty_vault("flow");
    let (mut session, info) = open_vault(d.0.to_str().unwrap()).unwrap();
    assert!(info.overview.stacks.is_empty());

    let info = create_stack(&mut session, "French Verbs", ids(1)).unwrap();
    assert_eq!(info.overview.stacks.len(), 1);
    assert_eq!(
        (
            info.overview.stacks[0].title.as_str(),
            info.overview.stacks[0].folder.as_str()
        ),
        ("French Verbs", "french-verbs")
    );
    assert!(d.0.join("french-verbs/_stack.md").is_file());

    let info = create_card(
        &mut session,
        "french-verbs",
        "",
        "Parler?\n\nTo speak",
        "to speak",
        ids(2),
    )
    .unwrap();
    assert_eq!(info.overview.stacks[0].cards, 1);
    let text = fs::read_to_string(d.0.join("french-verbs/parler.md")).unwrap();
    assert!(
        text.starts_with("---\nid: ")
            && text.contains("kind: card")
            && text.contains("\n???\nto speak"),
        "{text}"
    );
    assert!(
        info.overview.problems.is_empty(),
        "everything created parses back"
    );
    let again = create_card(&mut session, "french-verbs", "Parler?", "Q2", "A2", ids(3)).unwrap();
    assert_eq!(again.overview.stacks[0].cards, 2);
    assert!(
        d.0.join("french-verbs/parler-2.md").is_file(),
        "a clash gets a numbered name, nothing is overwritten"
    );
}
