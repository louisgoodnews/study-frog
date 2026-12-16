//! Builds the library rows: each item's row for the query language, with the familiarity of each stack that holds it.

use studyfrog_core::query_eval::Row;
use studyfrog_core::status::{effective_status, status_from_name};
use studyfrog_core::time::UnixMs;
use studyfrog_store::error::StoreError;
use studyfrog_store::item_meta::{ItemMeta, load_item_meta};
use studyfrog_store::items::{IndexedItem, load_indexed_items};
use studyfrog_store::overview::{StackRow, load_overview};

use super::types::LibraryItem;
use crate::fam_refs::{RefView, overall, reference_scores, views_by_item};
use crate::session::{ServiceError, VaultSession};
use crate::subjects::{load_subjects, stack_subjects, subjects_with_teachers};

/// Milliseconds in one day, used to turn Unix times into whole days.
const DAY_MS: i64 = 86_400_000;

/// A stack's folder and title and those of every stack above it, for `stack = ...`.
fn stack_chain(stacks: &[StackRow], folder: Option<&str>) -> Vec<String> {
    let Some(folder) = folder else {
        return Vec::new();
    };
    let mut chain = Vec::new();
    let mut upto = String::new();
    for part in folder.split('/') {
        upto = if upto.is_empty() {
            part.to_owned()
        } else {
            format!("{upto}/{part}")
        };
        chain.push(upto.clone());
        let title = stacks
            .iter()
            .find(|s| s.folder == upto)
            .map(|s| s.title.clone());
        chain.push(title.unwrap_or_else(|| upto.clone()));
    }
    chain
}

/// The whole day of a Unix time in milliseconds, or none when there is no time.
fn day_of(ms: Option<i64>) -> Option<i64> {
    ms.map(|m| m.div_euclid(DAY_MS))
}

/// The row of one item for the query language: its status, stacks, subjects, teachers, familiarity and dates.
fn row_of((item, meta): (&IndexedItem, &ItemMeta), shared: &Shared, refs: &[RefView]) -> Row {
    let status = effective_status(
        meta.status.as_deref().and_then(status_from_name),
        meta.reviews > 0,
    );
    let subjects = stack_subjects(shared.stacks, meta.stack.as_deref().unwrap_or(""));
    let teachers = subjects_with_teachers(&shared.book, &subjects)
        .into_iter()
        .filter_map(|(_, t)| t)
        .collect();
    Row {
        path: meta.path.clone(),
        title: meta.title.clone(),
        body: meta.body.clone(),
        kind: item.kind,
        status,
        stacks: stack_chain(shared.stacks, meta.stack.as_deref()),
        also_in: meta
            .also_in
            .iter()
            .filter_map(|f| shared.stacks.iter().find(|s| s.folder == *f))
            .map(|s| s.title.clone())
            .collect(),
        subjects,
        teachers,
        tags: item.tags.clone(),
        priority: item.priority,
        difficulty: item.difficulty,
        familiarity: overall(refs).0,
        due_day: day_of(meta.due_ms),
        reviews: meta.reviews,
        created_day: day_of(meta.created_ms),
        updated_day: day_of(meta.updated_ms),
        key: meta.key.clone(),
    }
}

/// What every row needs of the rest of the vault.
struct Shared<'a> {
    stacks: &'a [StackRow],
    book: studyfrog_config::subjects::SubjectBook,
}

/// Every item of the vault (stacks excluded) as a row, in path order.
pub fn load_library_rows(
    session: &VaultSession,
    now: UnixMs,
) -> Result<Vec<LibraryItem>, ServiceError> {
    rows_of(session, now).map_err(ServiceError::Store)
}

/// Every item of the vault as a library item, with its row and the references of the stacks that hold it.
fn rows_of(session: &VaultSession, now: UnixMs) -> Result<Vec<LibraryItem>, StoreError> {
    let conn = &session.conn;
    let stacks = load_overview(conn)?.stacks;
    let shared = Shared {
        book: load_subjects(session).0,
        stacks: &stacks,
    };
    let mut refs = views_by_item(&reference_scores(conn, now)?, &stacks);
    let meta = load_item_meta(conn)?;
    let rows = load_indexed_items(conn)?
        .iter()
        .filter_map(|item| {
            meta.get(&item.uid).map(|m| {
                let references = refs.remove(&item.uid).unwrap_or_default();
                LibraryItem {
                    uid: item.uid,
                    row: row_of((item, m), &shared, &references),
                    references,
                    color: m.color.clone(),
                }
            })
        })
        .collect();
    Ok(rows)
}
