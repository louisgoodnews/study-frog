use super::*;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn vault(label: &str) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!("studyfrog-xfer-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

pub(super) fn source(label: &str) -> (Dir, VaultSession) {
    let (d, _) = vault(label);
    let w = |p: &str, t: &str| {
        let f = d.0.join(p);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, t).unwrap();
    };
    w(
        "french/_stack.md",
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: French\n---\nAll about French.\n",
    );
    w(
        "french/verbs/_stack.md",
        "---\nid: 00000000000000000000000002\nkind: stack\ntitle: Verbs\n---\n",
    );
    w(
        "french/a.md",
        "---\nid: 0000000000000000000000000A\nkind: card\ntitle: Bonjour\ntags: [greeting, \"a,b\"]\nstatus: learning\npriority: high\n---\nHello, \"world\"\n???\nBonjour\nle monde\n",
    );
    w(
        "french/verbs/b.md",
        "---\nid: 0000000000000000000000000B\nkind: question\ntitle: Etre\n---\nTo be?\n???\nEtre\n",
    );
    w(
        "french/n.md",
        "---\nid: 0000000000000000000000000C\nkind: note\ntitle: Note\n---\nA note [[Bonjour]]\n",
    );
    w(
        "maths/_stack.md",
        "---\nid: 00000000000000000000000003\nkind: stack\ntitle: Maths\n---\n",
    );
    w(
        "maths/d.md",
        "---\nid: 0000000000000000000000000D\nkind: card\ntitle: Primes\n---\n2\n???\nprime\n",
    );
    fs::write(d.0.join("french/pic.png"), [137, 80, 78, 71]).unwrap();
    let (s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    (d, s)
}

pub(super) fn ids() -> IdSource {
    IdSource {
        now_ms: 1_800_000_000_000,
        random: [7; 10],
    }
}

pub(super) fn titles(s: &VaultSession) -> Vec<String> {
    let mut t: Vec<String> = studyfrog_store::item_meta::load_item_meta(&s.conn)
        .unwrap()
        .values()
        .map(|m| m.title.clone())
        .collect();
    t.sort();
    t
}

#[test]
pub(super) fn a_json_export_imports_into_an_empty_vault_with_the_same_items_and_files() {
    let (_a, s) = source("rt-src");
    let bundle = export_bundle(&s, None, false).unwrap();
    assert_eq!((bundle.stacks.len(), bundle.items.len()), (3, 4));
    let zip = export_json_zip(&bundle, "2026-11-03T00:00:00Z").unwrap();
    let files = read_zip(&zip).unwrap();
    assert!(files.iter().any(|(p, _)| p == "files/french/pic.png"));
    let json = String::from_utf8(
        files
            .iter()
            .find(|(p, _)| p == "export.json")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    let back = from_json(&json).unwrap();
    assert_eq!(
        back.items, bundle.items,
        "reading what was written gives the same items"
    );
    assert!(
        !json.contains("reviews"),
        "the default export has no scheduling"
    );

    let (d2, mut t) = vault("rt-dst");
    let mut b2 = from_json(&json).unwrap();
    b2.files = files
        .into_iter()
        .filter_map(|(p, d)| p.strip_prefix("files/").map(|r| (r.to_owned(), d)))
        .collect();
    let done = apply_import(&mut t, &b2, None, (Policy::Skip, false), ids()).unwrap();
    assert_eq!((done.created, done.skipped), (4, 0), "{:?}", done.notes);
    assert_eq!(titles(&t), titles(&s));
    assert!(d2.0.join("french/pic.png").is_file());
    let again = export_bundle(&t, None, false).unwrap();
    assert_eq!(
        again.items, bundle.items,
        "ids, text, tags, status and priority survive the trip"
    );
    assert!(
        again
            .stacks
            .iter()
            .any(|x| x.folder == "french" && x.description.contains("All about French"))
    );
}
