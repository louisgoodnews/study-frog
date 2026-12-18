use super::*;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn vault(label: &str) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!("studyfrog-mark-{label}-{}", std::process::id()));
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

pub(super) fn write(dir: &std::path::Path, rel: &str, content: &str) {
    let file = dir.join(rel);
    if let Some(p) = file.parent() {
        fs::create_dir_all(p).unwrap();
    }
    fs::write(&file, content).unwrap();
}

#[test]
pub(super) fn plan_unmark_reports_everything_that_changes() {
    let (d, mut s) = vault("plan");
    let stack_b_id = "00000000000000000000000002";
    write(
        &d.0,
        "french/_stack.md",
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: French\n---\n",
    );
    write(
        &d.0,
        "french/verbs/_stack.md",
        &format!(
            "---\nid: {stack_b_id}\nkind: stack\ntitle: Verbs\nstatus: learning\nsubjects: [Grammar]\n---\nDescription\n\n## Goals\n- Master irregular verbs\n- Learn conjugations\n"
        ),
    );
    write(
        &d.0,
        "french/verbs/_stack.toml",
        "[scheduler]\nalgorithm = \"sm-2\"\n",
    );
    write(
        &d.0,
        "french/verbs/irregular/_stack.md",
        "---\nid: 00000000000000000000000003\nkind: stack\ntitle: Irregular\n---\n",
    );
    write(
        &d.0,
        "french/verbs/avoir.md",
        "---\nid: 00000000000000000000000010\nkind: card\ntitle: Avoir\n---\nPrompt\n???\nAnswer\n",
    );
    write(
        &d.0,
        "german/shared.md",
        &format!(
            "---\nid: 00000000000000000000000020\nkind: card\ntitle: Shared\nreferenced_by: [{stack_b_id}]\n---\nQ\n???\nA\n"
        ),
    );
    write(
        &d.0,
        "german/_stack.md",
        "---\nid: 00000000000000000000000004\nkind: stack\ntitle: German\n---\n",
    );

    studyfrog_store::reindex::reindex(&mut s.conn, &s.root).unwrap();

    let plan = plan_unmark(&s, "french/verbs").unwrap();
    assert_eq!(plan.folder, "french/verbs");
    assert_eq!(plan.title, "Verbs");
    assert_eq!(plan.uid, Uid(2));
    assert!(plan.has_settings);
    assert_eq!(plan.status, Some(Status::Learning));
    assert_eq!(plan.goals_count, 2);
    assert_eq!(plan.subjects, vec!["Grammar"]);
    assert_eq!(plan.sub_stacks, vec!["french/verbs/irregular"]);
    assert_eq!(plan.items_count, 1);
    assert_eq!(plan.target_folder.as_deref(), Some("french"));
    assert_eq!(plan.target_title, "French");
    assert_eq!(plan.referencing_items.len(), 1);
    assert_eq!(plan.referencing_items[0].1, "german/shared.md");
}
