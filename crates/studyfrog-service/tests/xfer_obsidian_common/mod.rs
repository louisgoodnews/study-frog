#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Fixture vault folder for the Obsidian importer tests.

pub fn e(path: &str, text: &str) -> (String, Vec<u8>) {
    (path.to_owned(), text.as_bytes().to_vec())
}

pub fn vault_files() -> Vec<(String, Vec<u8>)> {
    vec![
        e("Root note.md", "Just text with #loose-tag here.\n"),
        e(
            "Biology/Cells.md",
            "---\ntitle: Cell notes\ntags: [bio, \"exam\"]\naliases:\n  - cells\ncssclass: wide\nlinks:\n  - a\n---\nSee [[Mitosis]] and ![[cell.png]] and ![alt](assets/organelle.jpg).\n> [!note] A callout\n==marked== text %%hidden%%\n![[Another note]]\n```dataview\nTABLE x\n```\nA line ^block-1\n",
        ),
        e(
            "Biology/Genetics/Mitosis.md",
            "---\ntags:\n  - bio\n  - genetics\n---\n# Heading\nBody\n",
        ),
        e("Biology/cell.png", "PNG"),
        e("Biology/assets/organelle.jpg", "JPG"),
        e(".obsidian/app.json", "{}"),
        e(".obsidian/notes.md", "ignored"),
        e("Unrelated.txt", "ignored"),
    ]
}
