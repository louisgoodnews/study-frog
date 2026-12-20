#![allow(clippy::unwrap_used, clippy::expect_used)]
//! The vault trash (STORY-0327): delete into `.trash`, restore, expiry after 30 days, emptying, and the
//! related items of a question.

use std::fs;
use std::path::{Path, PathBuf};

use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_service::trash::{EXPIRY_MS, now_ms};
use studyfrog_service::trash_expiry::{empty_trash, expire_due, list_trash};
use studyfrog_service::trash_move::trash_path;
use studyfrog_service::trash_restore::restore_entry;
use studyfrog_store::reindex::reindex;

mod question;
mod restore;

/// Removes the test vault when dropped.
pub struct Dir(pub PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Writes the files into a new vault, indexes it, and opens it.
pub fn setup(label: &str, files: &[(&str, &str)]) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!("studyfrog-trash-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (rel, content) in files {
        write(&dir, rel, content);
    }
    let (mut s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    reindex(&mut s.conn, &s.root).unwrap();
    (Dir(dir), s)
}

/// Writes one file of the vault, creating its folders.
pub fn write(dir: &Path, rel: &str, content: &str) {
    let file = dir.join(rel);
    if let Some(p) = file.parent() {
        fs::create_dir_all(p).unwrap();
    }
    fs::write(&file, content).unwrap();
}

/// The text of a note with the given identity and title.
pub fn note(id: &str, title: &str, body: &str) -> String {
    format!("---\nid: {id}\nkind: note\ntitle: {title}\n---\n{body}\n")
}

#[test]
/// Deleting an item moves it into the trash and the index no longer lists it.
pub fn test_delete_moves_into_trash_and_hides_the_item() {
    let (d, mut s) = setup(
        "delete",
        &[(
            "notes/a.md",
            &note("01000000000000000000000001", "A", "Body"),
        )],
    );
    let entry = trash_path(&mut s, "notes/a.md").unwrap();
    assert!(!d.0.join("notes/a.md").exists());
    assert_eq!(entry.parts.len(), 1);
    assert!(d.0.join(".trash").join(&entry.id).join("p0").is_file());
    assert_eq!(list_trash(&d.0).unwrap().len(), 1);
    assert!(now_ms() >= entry.deleted_ms);
}

#[test]
/// Emptying the trash deletes every entry at once.
pub fn test_empty_trash_deletes_every_entry() {
    let (d, mut s) = setup(
        "empty",
        &[
            ("notes/a.md", &note("01000000000000000000000002", "A", "x")),
            ("notes/b.md", &note("01000000000000000000000003", "B", "y")),
        ],
    );
    trash_path(&mut s, "notes/a.md").unwrap();
    trash_path(&mut s, "notes/b.md").unwrap();
    assert_eq!(empty_trash(&d.0).unwrap(), 2);
    assert!(list_trash(&d.0).unwrap().is_empty());
    assert!(!d.0.join(".trash").exists());
}

#[test]
/// Expiry deletes an entry older than thirty days and keeps a newer one.
pub fn test_expiry_deletes_only_entries_older_than_thirty_days() {
    let (d, mut s) = setup(
        "expiry",
        &[("notes/a.md", &note("01000000000000000000000004", "A", "x"))],
    );
    let entry = trash_path(&mut s, "notes/a.md").unwrap();
    assert_eq!(
        expire_due(&d.0, entry.deleted_ms + EXPIRY_MS - 1).unwrap(),
        0
    );
    assert_eq!(list_trash(&d.0).unwrap().len(), 1);
    assert_eq!(expire_due(&d.0, entry.deleted_ms + EXPIRY_MS).unwrap(), 1);
    assert!(list_trash(&d.0).unwrap().is_empty());
}
