//! Export: the library or one stack as JSON, CSV or Markdown (`docs/specs/interchange.md`).

use std::fs;
use std::path::Path;

use studyfrog_core::plan::ItemKind;
use studyfrog_md::doc::{Doc, doc_meta};
use studyfrog_md::extra::extra_value;
use studyfrog_store::item_meta::load_item_meta;
use studyfrog_store::overview::load_overview;
use studyfrog_store::reviews::load_reviews;

use crate::document::load_document;
use crate::session::{ServiceError, VaultSession};
use crate::xfer_model::{Bundle, XAverage, XItem, XReview, XStack, XStackMemory};
use crate::xfer_zip::write_zip;

/// The file extensions of the media files that an export includes.
const FILE_EXTS: [&str; 5] = ["png", "jpg", "jpeg", "gif", "pdf"];
/// The most media files one export includes.
const MAX_FILES: usize = 2_000;

/// The scheduling data of an export: its reviews, stack memories and average.
type SchedData<'a> = (&'a [XReview], Vec<XStackMemory>, Option<XAverage>);

/// True when a folder is inside the export scope, or when there is no scope.
fn in_scope(folder: &str, scope: Option<&str>) -> bool {
    scope.is_none_or(|s| folder == s || folder.starts_with(&format!("{s}/")))
}

/// Builds the export item for a document, placed in its stack and in any other stacks it is listed in.
fn item_of(
    doc: &Doc,
    (stack, also_in): (&str, Vec<String>),
    scheduling: Option<SchedData<'_>>,
) -> XItem {
    let m = doc_meta(doc);
    let (kind, text, answer) = match doc {
        Doc::Card(d) => (ItemKind::Card, d.front.clone(), d.back.clone()),
        Doc::Question(d) => (ItemKind::Question, d.prompt.clone(), d.reference.clone()),
        Doc::Note(d) => (ItemKind::Note, d.body.clone(), String::new()),
        Doc::Stack(d) => (ItemKind::Note, d.body.clone(), String::new()),
        Doc::Diary(d) => (ItemKind::Note, d.body.clone(), String::new()),
    };
    let (reviews, stacks, average) = match scheduling {
        Some((r, s, a)) => (r.to_vec(), s, a),
        None => (Vec::new(), Vec::new(), None),
    };
    let mut extra = Vec::new();
    for key in ["answer_type", "color", "source"] {
        if let Some(val) = extra_value(doc, key) {
            extra.push((key.to_owned(), val));
        }
    }
    XItem {
        id: Some(m.uid),
        kind,
        title: m.title.clone(),
        text,
        answer,
        tags: m.tags.clone(),
        stack: stack.to_owned(),
        also_in,
        status: extra_value(doc, "status"),
        priority: extra_value(doc, "priority"),
        difficulty: extra_value(doc, "difficulty"),
        reviews,
        stacks,
        average,
        extra,
    }
}

/// Collects the media files under a folder, up to the file limit, with paths relative to the root.
fn files_under(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
    let Ok(read) = fs::read_dir(dir) else { return };
    for entry in read.flatten() {
        let path = entry.path();
        if out.len() >= MAX_FILES || entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if path.is_dir() {
            files_under(root, &path, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| FILE_EXTS.contains(&e.to_lowercase().as_str()))
        {
            let rel = path
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().replace('\\', "/"));
            if let (Ok(rel), Ok(bytes)) = (rel, fs::read(&path)) {
                out.push((rel, bytes));
            }
        }
    }
}

mod bundle;
pub use bundle::*;
