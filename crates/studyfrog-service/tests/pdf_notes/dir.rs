use super::*;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn session(label: &str) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!("studyfrog-pnotes-{label}-{}", std::process::id()));
    fs::create_dir_all(dir.join("bio")).unwrap();
    fs::write(
        dir.join("bio/_stack.md"),
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: Bio\n---\n",
    )
    .unwrap();
    fs::write(dir.join("bio/three.pdf"), pdfmake::three()).unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

pub(super) fn ids(n: u8) -> IdSource {
    IdSource {
        now_ms: 1_800_000_000_000,
        random: [n; 10],
    }
}

pub(super) fn req<'a>(first: usize, last: usize, selection: Option<&'a str>) -> NoteRequest<'a> {
    NoteRequest {
        pdf: "bio/three.pdf",
        first,
        last,
        selection,
        folder: "bio",
        title: "",
        pictures: &[],
    }
}

#[test]
pub(super) fn text_broken_into_lines_becomes_running_text_with_headings_and_lists_kept() {
    assert_eq!(
        reflow("The cell divi-\nsion starts\nhere.\n\nNext para"),
        "The cell division starts here.\n\nNext para"
    );
    assert_eq!(reflow("# Title\n\n- one\n- two"), "# Title\n\n- one\n- two");
    assert_eq!(
        reflow("well-\nKnown thing"),
        "well- Known thing",
        "a capital after a hyphen keeps the hyphen"
    );
    assert_eq!(reflow("  \n\n"), "");
    assert_eq!(reflow("a\r\nb"), "a b");
}

#[test]
pub(super) fn pages_become_a_note_with_a_source_key_and_the_page_lists_it() {
    let (dir, mut s) = session("pages");
    let (_, made) = note_from_pdf(&mut s, &req(1, 2, None), ids(1)).unwrap();
    assert!(made.title.contains("pages 2 to 3"), "{}", made.title);
    let text = fs::read_to_string(dir.0.join(&made.path)).unwrap();
    assert!(text.contains("source: \"bio/three.pdf#page=2\""), "{text}");
    assert!(
        text.contains("Beta") && text.contains("Gamma") && !text.contains("Alpha"),
        "{text}"
    );
    let found = items_made_from(&s.conn, "bio/three.pdf", Some(1)).unwrap();
    assert_eq!(
        (found.len(), found[0].kind.as_str(), found[0].page),
        (1, "note", Some(1))
    );
    assert!(
        items_made_from(&s.conn, "bio/three.pdf", Some(0))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        items_made_from(&s.conn, "bio/three.pdf", None)
            .unwrap()
            .len(),
        1
    );
}

#[test]
pub(super) fn a_selection_is_used_instead_of_the_pages_and_a_title_can_be_given() {
    let (dir, mut s) = session("selection");
    let r = NoteRequest {
        title: "My excerpt",
        ..req(0, 0, Some("only this\npart"))
    };
    let (_, made) = note_from_pdf(&mut s, &r, ids(2)).unwrap();
    assert_eq!(made.title, "My excerpt");
    let text = fs::read_to_string(dir.0.join(&made.path)).unwrap();
    assert!(
        text.contains("only this part") && !text.contains("Alpha"),
        "{text}"
    );
}

#[test]
pub(super) fn bad_requests_are_refused() {
    let (_d, mut s) = session("bad");
    assert!(
        note_from_pdf(&mut s, &req(0, 9, None), ids(3)).is_err(),
        "no such page"
    );
    let outside = NoteRequest {
        pdf: "../x.pdf",
        ..req(0, 0, None)
    };
    assert!(note_from_pdf(&mut s, &outside, ids(3)).is_err());
    let not_stack = NoteRequest {
        folder: "nowhere",
        ..req(0, 0, None)
    };
    assert!(note_from_pdf(&mut s, &not_stack, ids(3)).is_err());
}

#[test]
pub(super) fn a_source_splits_into_path_and_page() {
    assert_eq!(split_source("a/b.pdf#page=12"), ("a/b.pdf", Some(11)));
    assert_eq!(split_source("a/b.pdf"), ("a/b.pdf", None));
    assert_eq!(split_source("a/b.pdf#page=0"), ("a/b.pdf", None));
}
