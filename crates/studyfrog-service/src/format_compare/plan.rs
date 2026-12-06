//! Giving a run's items their compared formats from their decks' assignments, and reading them back.

use std::collections::{BTreeMap, HashMap, HashSet};

use studyfrog_core::format_compare::{ComparedFormat, presented_format};
use studyfrog_core::run::{Run, RunMode};
use studyfrog_core::uid::Uid;
use studyfrog_store::format_run::{insert_run_formats, load_run_formats};
use studyfrog_store::overview::{IndexedItem, load_indexed_items, stack_folders};

use super::assign_deck;
use crate::session::{ServiceError, VaultSession};

/// The format each item of a run is presented in, for the items the run compares.
pub fn run_formats_of(
    session: &VaultSession,
    run: Uid,
) -> Result<HashMap<Uid, ComparedFormat>, ServiceError> {
    load_run_formats(&session.conn, run).map_err(ServiceError::Store)
}

/// Give the items of a new Flip or Answer run their formats from their decks' assignments, and log them.
///
/// For each deck with the comparison on, the deck's items are assigned first if they have none (seeded with the
/// run's seed and logged). A queued item is then presented in its assigned format when the run can show that format
/// for it (`presented_format`); other items are not compared in this run. Returns how many items the run compares.
/// Exam and match runs are never compared, and decks with the comparison off assign and log nothing.
pub fn plan_run_formats(
    session: &VaultSession,
    run: &Run,
    now_ms: i64,
) -> Result<usize, ServiceError> {
    if !matches!(run.mode, RunMode::Flip | RunMode::Answer) {
        return Ok(0);
    }
    let folders: HashMap<Uid, String> = stack_folders(&session.conn)
        .map_err(ServiceError::Store)?
        .into_iter()
        .collect();
    let indexed = load_indexed_items(&session.conn).map_err(ServiceError::Store)?;
    let queued: HashSet<Uid> = run.queue.iter().copied().collect();
    let mut decks: BTreeMap<&str, Vec<&IndexedItem>> = BTreeMap::new();
    for it in &indexed {
        if let Some(folder) = folders.get(&it.stack) {
            decks.entry(folder.as_str()).or_default().push(it);
        }
    }
    let mut rows = Vec::new();
    for (folder, items) in decks {
        let uids: Vec<Uid> = items.iter().map(|i| i.uid).collect();
        let Some(assigned) = assign_deck(session, folder, &uids, run.plan.seed, now_ms)? else {
            continue;
        };
        let by_uid: HashMap<Uid, &IndexedItem> = items.iter().map(|i| (i.uid, *i)).collect();
        for a in assigned.iter().filter(|a| queued.contains(&a.item)) {
            let Some(it) = by_uid.get(&a.item) else {
                continue;
            };
            if let Some(format) = presented_format(a.format, it.cloze) {
                rows.push((it.uid, folder.to_owned(), it.stack, format, a.seed));
            }
        }
    }
    let n = rows.len();
    insert_run_formats(&session.conn, run.uid, &rows).map_err(ServiceError::Store)?;
    Ok(n)
}
