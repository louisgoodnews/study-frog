#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Obsidian importer: folders, notes, front matter, tags, pictures, unsupported syntax counted, hostile folders.

mod xfer_obsidian_common;

use xfer_obsidian_common::*;

use studyfrog_service::xfer_obsidian::from_entries;

#[test]
fn folders_become_stacks_notes_keep_front_matter_links_tags_and_pictures() {
    let b = from_entries(&vault_files()).unwrap();
    let folders: Vec<&str> = b.stacks.iter().map(|s| s.folder.as_str()).collect();
    assert_eq!(folders, ["Obsidian", "Biology", "Biology/Genetics"]);
    assert_eq!(
        b.items.len(),
        3,
        "the .obsidian folder and other files are left out"
    );
    let cells = b.items.iter().find(|i| i.title == "Cell notes").unwrap();
    assert_eq!(cells.stack, "Biology");
    assert_eq!(cells.tags, ["bio", "exam"], "front-matter tags first");
    assert_eq!(cells.extra, [("cssclass".to_owned(), "wide".to_owned())]);
    assert!(cells.text.contains("[[Mitosis]]"), "wikilinks are kept");
    assert!(
        cells.text.contains("![](images/obsidian/cell.png)")
            && cells.text.contains("![](images/obsidian/organelle.jpg)")
    );
    let paths: Vec<&str> = b.files.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        paths,
        ["images/obsidian/cell.png", "images/obsidian/organelle.jpg"]
    );
    let mitosis = b.items.iter().find(|i| i.title == "Mitosis").unwrap();
    assert_eq!(mitosis.tags, ["bio", "genetics"]);
    let root = b.items.iter().find(|i| i.title == "Root note").unwrap();
    assert_eq!(
        (root.stack.as_str(), root.tags.as_slice()),
        ("Obsidian", ["loose-tag".to_owned()].as_slice())
    );
}

#[test]
fn syntax_that_is_not_supported_stays_as_text_and_is_counted_for_the_preview() {
    let b = from_entries(&vault_files()).unwrap();
    let all = b.warnings.join(" | ");
    for expect in [
        "1 callouts",
        "1 dataview blocks",
        "1 comments",
        "1 highlights",
        "1 block references",
        "1 embedded notes",
        "aliases",
        "links",
    ] {
        assert!(all.contains(expect), "missing {expect:?} in {all}");
    }
    let cells = b.items.iter().find(|i| i.title == "Cell notes").unwrap();
    assert!(
        cells.text.contains("> [!note] A callout")
            && cells.text.contains("==marked==")
            && cells.text.contains("![[Another note]]")
    );
}
