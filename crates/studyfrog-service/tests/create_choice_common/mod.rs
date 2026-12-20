#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Fixture vault and item builders for the choice-question tests.

use std::fs;
use std::path::PathBuf;

use studyfrog_md::doc::Doc;
use studyfrog_service::create::IdSource;
use studyfrog_service::create_more::{NewItem, NewKind, create_item};
use studyfrog_service::session::{ServiceError, VaultSession, open_vault};

pub struct Dir(pub PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn vault(label: &str) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!("studyfrog-choice-{label}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

pub fn ids(n: u8) -> IdSource {
    IdSource {
        now_ms: 1_800_000_000_000 + u64::from(n),
        random: [n; 10],
    }
}

pub fn item(
    kind: NewKind,
    title: &'static str,
    text: &'static str,
    answer_type: Option<&'static str>,
    parent: Option<&'static str>,
) -> NewItem<'static> {
    NewItem {
        hint: "",
        answer_type,
        source: None,
        kind,
        title,
        text,
        answer: "",
        tags: &[],
        parent,
        priority: None,
        difficulty: None,
        also_in: None,
    }
}

pub fn make_stack(s: &mut VaultSession) {
    create_item(s, &item(NewKind::Stack, "French", "", None, None), ids(1)).unwrap();
}

pub fn refusal(r: Result<(), ServiceError>) -> String {
    match r {
        Err(ServiceError::Invalid(m)) => m,
        other => panic!("expected a refusal: {other:?}"),
    }
}

/// The option lines of a question live in its prompt (the text before its answer separator).
pub fn prompt_of(doc: &Doc) -> String {
    match doc {
        Doc::Question(q) => q.prompt.clone(),
        other => panic!("expected a question: {other:?}"),
    }
}
