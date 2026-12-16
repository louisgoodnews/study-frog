//! Writing a bundle into the vault after the dry run.

use studyfrog_core::uid::Uid;
use studyfrog_md::render::render_doc;

use super::done::ImportDone;
use super::item_doc::doc_of;
use super::reviews::insert_reviews;
use super::stacks::ensure_stacks;
use crate::create::{IdSource, refresh, render_error, slug, unique_name, write_new};
use crate::import::nth;
use crate::session::{ServiceError, VaultSession};
use crate::xfer_model::{Bundle, XItem};
use crate::xfer_plan::{Policy, Verdict, find, known, label, plan_import};

/// Write the bundle: new items are created, duplicates are handled by `policy`, and nothing is written for items with errors.
pub fn apply_import(
    session: &mut VaultSession,
    b: &Bundle,
    target: Option<&str>,
    (policy, with_schedule): (Policy, bool),
    ids: IdSource,
) -> Result<ImportDone, ServiceError> {
    let plan = plan_import(session, b, target)?;
    let k = known(session)?;
    let (mut created, mut replaced, mut skipped, mut stacks) = (0, 0, 0, 0);
    let mut notes = plan.warnings.clone();
    let mut named: Vec<crate::xfer_refs::Named> = Vec::new();
    let mut histories: Vec<(Uid, &XItem)> = Vec::new();
    for (n, (item, line)) in b.items.iter().zip(&plan.lines).enumerate() {
        let (uid, path) = match (&line.verdict, policy) {
            (Verdict::Error(e), _) => {
                notes.push(format!("{}: {e}", line.title));
                skipped += 1;
                continue;
            }
            (Verdict::Duplicate(_), Policy::Skip) => {
                skipped += 1;
                continue;
            }
            (Verdict::Duplicate(p), Policy::Replace) => (
                find(&k, item, &line.folder).map_or(Uid(0), |e| e.0),
                Some(p.clone()),
            ),
            (Verdict::Duplicate(_), Policy::KeepBoth) => (fresh_uid(ids, n), None),
            (Verdict::Create, _) => (item.id.unwrap_or_else(|| fresh_uid(ids, n)), None),
        };
        ensure_stacks(session, &line.folder, b, ids, &mut stacks)?;
        let doc = crate::item_keys::with_new_key(
            &session.conn,
            doc_of(item, uid, nth(ids, n), &mut notes),
        )?;
        let text = render_doc(&doc).map_err(render_error)?;
        let file = match &path {
            Some(p) => p.clone(),
            None => {
                let dir = session.root.join(&line.folder);
                format!(
                    "{}/{}",
                    line.folder,
                    unique_name(&slug(&label(item)), ".md", |c| dir.join(c).exists())
                )
            }
        };
        write_new(&session.root.join(&file), &text)?;
        if !item.also_in.is_empty() {
            named.push((file.clone(), item.also_in.clone()));
        }
        if path.is_some() {
            replaced += 1;
        } else {
            created += 1;
            if with_schedule && !item.reviews.is_empty() {
                histories.push((uid, item));
            }
        }
    }
    crate::xfer_files::copy_files(session, b);
    notes.extend(crate::xfer_refs::link_references(
        session,
        (&named, b),
        ids,
        &mut stacks,
    )?);
    let info = refresh(session)?;
    // After the reindex, so each history lands in the stack the item now lives in.
    for (uid, item) in histories {
        insert_reviews(session, uid, item);
    }
    Ok(ImportDone {
        created,
        replaced,
        skipped,
        notes,
        info,
    })
}

/// A new item id derived from the import clock and the item's position `n`.
fn fresh_uid(ids: IdSource, n: usize) -> Uid {
    studyfrog_md::ulid::compose_ulid(ids.now_ms, nth(ids, n).random)
}
