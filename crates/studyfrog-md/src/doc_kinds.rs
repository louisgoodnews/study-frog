//! The kinds of document and the front-matter keys each one understands. Re-exported from [`crate::doc`].

use crate::doc::Doc;

/// The `kind` front-matter value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `stack`
    Stack,
    /// `note`
    Note,
    /// `card`
    Card,
    /// `question`
    Question,
    /// `diary`
    Diary,
}

/// Name as written in front-matter.
pub fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Stack => "stack",
        Kind::Note => "note",
        Kind::Card => "card",
        Kind::Question => "question",
        Kind::Diary => "diary",
    }
}

/// Inverse of [`kind_name`].
pub fn kind_from_name(name: &str) -> Option<Kind> {
    [
        Kind::Stack,
        Kind::Note,
        Kind::Card,
        Kind::Question,
        Kind::Diary,
    ]
    .into_iter()
    .find(|k| kind_name(*k) == name)
}

/// The kind of a parsed document.
pub fn doc_kind(doc: &Doc) -> Kind {
    match doc {
        Doc::Stack(_) => Kind::Stack,
        Doc::Note(_) => Kind::Note,
        Doc::Card(_) => Kind::Card,
        Doc::Question(_) => Kind::Question,
        Doc::Diary(_) => Kind::Diary,
    }
}

/// Front-matter keys every kind understands.
const COMMON: [&str; 7] = [
    "id", "kind", "title", "tags", "aliases", "created", "updated",
];

/// Front-matter keys only diary entries understand.
const DIARY_OWN: [&str; 19] = [
    "date",
    "study_minutes",
    "runs",
    "stacks",
    "items",
    "exams",
    "performance",
    "success",
    "confidence",
    "effort",
    "focus",
    "energy",
    "difficulty",
    "satisfaction",
    "understanding",
    "mood",
    "stress",
    "motivation",
    "sleep",
];

/// Keys this kind understands; every other top-level key is preserved as an unknown entry.
pub fn known_keys(kind: Kind) -> Vec<&'static str> {
    let own: &[&str] = match kind {
        Kind::Stack => &["description"],
        Kind::Note => &["rehearse_title"],
        Kind::Card => &["reversible"],
        Kind::Question => &["accepted", "rubric", "min_score"],
        Kind::Diary => &DIARY_OWN,
    };
    COMMON.iter().chain(own).copied().collect()
}
