use super::*;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn vault(label: &str) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!("studyfrog-item-{label}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

pub(super) fn ids(n: u8) -> IdSource {
    IdSource {
        now_ms: 1_800_000_000_000 + u64::from(n),
        random: [n; 10],
    }
}

pub(super) fn item(
    kind: NewKind,
    title: &'static str,
    text: &'static str,
    answer: &'static str,
    parent: Option<&'static str>,
) -> NewItem<'static> {
    NewItem {
        hint: "",
        answer_type: None,
        source: None,
        kind,
        title,
        text,
        answer,
        tags: &[],
        parent,
        priority: None,
        difficulty: None,
        also_in: None,
    }
}

pub(super) fn make(s: &mut VaultSession, n: u8, i: NewItem<'_>) -> Result<(), ServiceError> {
    create_item(s, &i, ids(n)).map(drop)
}

#[test]
pub(super) fn stacks_nest_and_the_overview_reports_each_ones_parent_in_tree_order() {
    let (d, mut s) = vault("nest");
    make(
        &mut s,
        1,
        item(NewKind::Stack, "French", "All about French", "", None),
    )
    .unwrap();
    make(
        &mut s,
        2,
        item(NewKind::Stack, "Verbs", "", "", Some("french")),
    )
    .unwrap();
    make(
        &mut s,
        3,
        item(NewKind::Stack, "Irregular", "", "", Some("french/verbs")),
    )
    .unwrap();
    let (info, created) =
        create_item(&mut s, &item(NewKind::Stack, "Maths", "", "", None), ids(4)).unwrap();
    assert_eq!(created.path, "maths/_stack.md");
    assert!(d.0.join("french/verbs/irregular/_stack.md").is_file());

    let rows: Vec<(&str, Option<&str>)> = info
        .overview
        .stacks
        .iter()
        .map(|r| (r.folder.as_str(), r.parent.as_deref()))
        .collect();
    assert_eq!(
        rows,
        [
            ("french", None),
            ("french/verbs", Some("french")),
            ("french/verbs/irregular", Some("french/verbs")),
            ("maths", None)
        ]
    );
    let french = fs::read_to_string(d.0.join("french/_stack.md")).unwrap();
    assert!(
        french.contains("All about French"),
        "the description is kept: {french}"
    );
}
