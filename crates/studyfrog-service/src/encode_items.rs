//! Load and scaffold items for Initial Learning (`Encode`) sessions (`EPIC-080`).
//!
//! Supports `Card`, `Question`, and `Note` items without extra authoring work (`SG-MECH-03`),
//! prioritizing unseen (`reviews == 0`) and low-familiarity items (`PracticeOnly`).

use studyfrog_core::plan::ItemKind;
use studyfrog_core::time::UnixMs;
use studyfrog_md::doc::Doc;
use studyfrog_rehearsal::encode_gate::{EncodeItem, ScaffoldKind};

use crate::content::load_doc;
use crate::library_rows::{LibraryItem, load_library_rows};
use crate::match_text::strip_markdown;
use crate::session::{ServiceError, VaultSession};

/// Default maximum batch size for an Initial Learning (`Encode`) session.
pub const DEFAULT_ENCODE_LIMIT: usize = 8;

/// Synthesize a non-authoring-burden scaffold (`hint`, `scaffold`) from a vault document.
fn build_encode_item(item: &LibraryItem, doc: &Doc) -> Option<EncodeItem> {
    let is_new = item.row.reviews == 0;
    let title = if item.row.title.trim().is_empty() {
        "Untitled".to_owned()
    } else {
        item.row.title.clone()
    };
    match doc {
        Doc::Card(c) => {
            let prompt = strip_markdown(&c.front);
            let answer = strip_markdown(&c.back);
            if prompt.is_empty() || answer.is_empty() {
                return None;
            }
            let hint = first_clause(&answer);
            Some(EncodeItem {
                uid: item.uid,
                title,
                prompt,
                answer,
                hint: format!("Worked cue: {hint}"),
                scaffold: ScaffoldKind::WorkedCue,
                is_new,
            })
        }
        Doc::Question(q) => {
            let prompt = strip_markdown(&q.prompt);
            let answer = strip_markdown(&q.reference);
            if prompt.is_empty() || answer.is_empty() {
                return None;
            }
            let cue = first_clause(&answer);
            Some(EncodeItem {
                uid: item.uid,
                title,
                prompt,
                answer,
                hint: format!("Self-explanation: How does \"{cue}\" connect to this question?"),
                scaffold: ScaffoldKind::ElaborativePrompt,
                is_new,
            })
        }
        Doc::Note(n) => {
            let body = strip_markdown(&n.body);
            if body.is_empty() {
                return None;
            }
            let chunk = first_clause(&body);
            Some(EncodeItem {
                uid: item.uid,
                title: title.clone(),
                prompt: format!("Explain the core idea of \"{title}\" in your own words."),
                answer: body,
                hint: format!("Concept chunk: {chunk}"),
                scaffold: ScaffoldKind::ConceptChunk,
                is_new,
            })
        }
        Doc::Stack(_) | Doc::Diary(_) => None,
    }
}

fn first_clause(text: &str) -> String {
    let trimmed = text.trim();
    let end = trimmed
        .char_indices()
        .take(10)
        .last()
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(trimmed.len());
    let words: Vec<&str> = trimmed.split_whitespace().take(8).collect();
    if words.is_empty() {
        trimmed[..end].to_owned()
    } else if trimmed.split_whitespace().count() > 8 {
        format!("{}...", words.join(" "))
    } else {
        words.join(" ")
    }
}

fn in_stack(item: &LibraryItem, stack_folder: Option<&str>) -> bool {
    if !matches!(
        item.row.kind,
        ItemKind::Card | ItemKind::Question | ItemKind::Note
    ) {
        return false;
    }
    let Some(folder) = stack_folder else {
        return true;
    };
    let prefix = format!("{folder}/");
    item.row.path == folder || item.row.path.starts_with(&prefix)
}

/// Load `EncodeItem`s from the vault, prioritizing unseen (`reviews == 0`) and low-familiarity items.
pub fn load_encode_items(
    session: &VaultSession,
    stack_folder: Option<&str>,
    now: UnixMs,
    limit: usize,
) -> Result<Vec<EncodeItem>, ServiceError> {
    let mut rows: Vec<LibraryItem> = load_library_rows(session, now)?
        .into_iter()
        .filter(|it| in_stack(it, stack_folder))
        .collect();
    rows.sort_by(|a, b| {
        let a_new = a.row.reviews == 0;
        let b_new = b.row.reviews == 0;
        b_new
            .cmp(&a_new)
            .then_with(|| {
                let fa = a.row.familiarity.unwrap_or(-1.0);
                let fb = b.row.familiarity.unwrap_or(-1.0);
                fa.total_cmp(&fb)
            })
            .then_with(|| a.row.path.cmp(&b.row.path))
    });

    let cap = limit.max(1);
    let mut out = Vec::new();
    for item in rows {
        if out.len() >= cap {
            break;
        }
        let Ok(doc) = load_doc(session, item.uid) else {
            continue;
        };
        if let Some(encoded) = build_encode_item(&item, &doc) {
            out.push(encoded);
        }
    }
    Ok(out)
}
