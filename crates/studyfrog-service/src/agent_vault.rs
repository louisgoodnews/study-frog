//! What the agent reads from the vault and what it may write back: the context for a wiki session or
//! an exam, applying a proposal the user accepted, and recording exam verdicts as reviews.

use studyfrog_agent::exam::{ExamItem, ExamResult, Verdict};
use studyfrog_core::plan::ItemKind;
use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::doc::Doc;
use studyfrog_md::ulid::{format_ulid, parse_ulid};
use studyfrog_store::home::{item_index, row_in_stack};

use crate::content::load_doc;
use crate::session::{ServiceError, VaultSession, current_settings};

pub use self::wiki::{CONTEXT_BUDGET, ITEM_BUDGET, WikiContext, wiki_context};

mod wiki;

/// Up to `count` cards and questions of the chosen stacks, in vault order, for an exam.
pub fn exam_items(
    session: &VaultSession,
    folders: &[String],
    count: usize,
) -> Result<Vec<ExamItem>, ServiceError> {
    let rows = item_index(&session.conn).map_err(ServiceError::Store)?;
    let mut out = Vec::new();
    for row in rows
        .into_iter()
        .filter(|r| r.kind != ItemKind::Note && folders.iter().any(|f| row_in_stack(r, f)))
    {
        if out.len() >= count {
            break;
        }
        let c = match load_doc(session, row.uid)? {
            Doc::Card(d) => (d.front, d.back),
            Doc::Question(d) => (d.prompt, d.reference),
            _ => continue,
        };
        out.push(ExamItem {
            uid: format_ulid(row.uid),
            prompt: c.0,
            reference: c.1,
        });
    }
    Ok(out)
}

/// The rating an exam verdict stands for.
pub fn rating_of(v: Verdict) -> Rating {
    match v {
        Verdict::Correct => Rating::Good,
        Verdict::Partial => Rating::Hard,
        Verdict::Incorrect => Rating::Again,
    }
}

/// Record the verdicts as reviews (the same way a rehearsal run does); returns how many.
pub fn record_exam(
    session: &mut VaultSession,
    results: &[ExamResult],
    now: UnixMs,
) -> Result<u32, ServiceError> {
    let vault = current_settings(session);
    let tx = session
        .conn
        .transaction()
        .map_err(|e| ServiceError::Invalid(e.to_string()))?;
    let mut n = 0;
    for r in results {
        let Some(uid) = parse_ulid(&r.uid) else {
            continue;
        };
        crate::rehearse::rate_item(&tx, uid, (rating_of(r.verdict), None), now, &vault)
            .map_err(ServiceError::Store)?;
        n += 1;
    }
    tx.commit()
        .map_err(|e| ServiceError::Invalid(e.to_string()))?;
    let _ = Uid(0);
    Ok(n)
}

pub use crate::agent_apply::{Applied, apply_changes};
