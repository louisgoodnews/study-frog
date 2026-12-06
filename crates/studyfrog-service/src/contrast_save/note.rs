//! The comparison note: one note that links the items of a contrastive drill and tells their distinction.

use std::fs;

use studyfrog_core::uid::Uid;
use studyfrog_md::doc::{Doc, NoteDoc};
use studyfrog_md::extra::{extra_value, with_extra};
use studyfrog_md::parse::parse_doc;
use studyfrog_md::render::render_doc;
use studyfrog_md::ulid::format_ulid;

use super::{COMPARES_FIELD, Touched, io};
use crate::contrast::{HINT, load_contrast, titles};
use crate::create::{IdSource, meta, render_error, slug, unique_name, write_new};
use crate::document::load_document;
use crate::session::{ServiceError, VaultSession};

/// The body of a comparison note: the linked items, the distinction, then each item's question and answer.
fn note_body(s: &VaultSession, uids: &[Uid], text: &str) -> Result<String, ServiceError> {
    let items = load_contrast(s, uids)?;
    let links: Vec<String> = items.iter().map(|i| format!("[[{}]]", i.title)).collect();
    let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut body = format!(
        "Telling apart {}.\n\n{HINT}: {one_line}\n",
        links.join(", ")
    );
    for i in &items {
        let answer = crate::contrast::answer_core(&i.answer);
        body.push_str(&format!(
            "\n## [[{}]]\n\n**Asks:** {}\n\n**Answers:** {}\n",
            i.title, i.prompt, answer
        ));
    }
    Ok(body)
}

/// The comparison note of the folder that compares exactly `key`, if there is one.
fn existing_note(s: &VaultSession, folder: &str, key: &str) -> Option<(String, Doc)> {
    let dir = fs::read_dir(s.root.join(folder)).ok()?;
    dir.filter_map(Result::ok).find_map(|e| {
        let name = e.file_name().to_string_lossy().into_owned();
        let doc = parse_doc(&fs::read_to_string(e.path()).ok()?).ok()?;
        let rel = if folder.is_empty() {
            name
        } else {
            format!("{folder}/{name}")
        };
        (extra_value(&doc, COMPARES_FIELD).as_deref() == Some(key)).then_some((rel, doc))
    })
}

/// Write the comparison note of the items `uids`: rewrite the existing one, or create it in the first item's
/// folder. Returns the file it touched and the text it had before.
pub(super) fn note(
    s: &VaultSession,
    uids: &[Uid],
    text: &str,
    ids: IdSource,
) -> Result<Touched, ServiceError> {
    let first = load_document(s, uids[0])?;
    let folder = first
        .path
        .rsplit_once('/')
        .map_or("", |(f, _)| f)
        .to_owned();
    let mut sorted: Vec<String> = uids.iter().map(|u| format_ulid(*u)).collect();
    sorted.sort();
    let key = format!("\"{}\"", sorted.join(" "));
    let body = note_body(s, uids, text)?;
    if let Some((rel, mut doc)) = existing_note(s, &folder, key.trim_matches('"')) {
        let old = fs::read_to_string(s.root.join(&rel)).map_err(|e| io(&rel, &e))?;
        if let Doc::Note(n) = &mut doc {
            n.body = body;
        }
        write_new(&s.root.join(&rel), &render_doc(&doc).map_err(render_error)?)?;
        return Ok(vec![(rel, Some(old))]);
    }
    let docs = uids
        .iter()
        .map(|u| load_document(s, *u).map(|l| l.doc))
        .collect::<Result<Vec<_>, _>>()?;
    let title = format!("Comparison: {}", titles(&docs).join(" vs "));
    let doc = Doc::Note(NoteDoc {
        meta: meta(&title, &[], ids),
        rehearse_title: false,
        body,
        extra: Vec::new(),
    });
    let doc = with_extra(&doc, COMPARES_FIELD, Some(&key));
    let dir = s.root.join(&folder);
    let name = unique_name(&slug(&title), ".md", |n| dir.join(n).exists());
    write_new(&dir.join(&name), &render_doc(&doc).map_err(render_error)?)?;
    let rel = if folder.is_empty() {
        name
    } else {
        format!("{folder}/{name}")
    };
    Ok(vec![(rel, None)])
}
