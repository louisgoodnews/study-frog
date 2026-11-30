//! A finished match round, stored as a practice-only run (STORY-0259): mode `match`, one rating per pair
//! (Good when the pair was matched with no wrong tap, Again otherwise). The schedule is not changed and no
//! review is written, so the round counts in the run history and the reports but nowhere else.

use rusqlite::Connection;
use studyfrog_core::event::{EventKind, RunEvent};
use studyfrog_core::plan::plan_sequential;
use studyfrog_core::review::Rating;
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::compose_ulid;
use studyfrog_store::error::sql_err;
use studyfrog_store::runs::{append_events, insert_run};

use crate::create::IdSource;
use crate::session::ServiceError;

/// One pair of the round: its item and whether it was matched with no wrong tap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchPair {
    /// The vault item the pair came from.
    pub item: Uid,
    /// True when no wrong tap was made on the pair.
    pub first_try: bool,
}

/// A finished round: its pairs and how long it took, in milliseconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchRound {
    /// The pairs, in the order they were dealt.
    pub pairs: Vec<MatchPair>,
    /// Active time from the first tile to the last match.
    pub elapsed_ms: u32,
}

/// The rating a pair counts for in the run history.
pub fn rating_of(pair: &MatchPair) -> Rating {
    if pair.first_try {
        Rating::Good
    } else {
        Rating::Again
    }
}

/// The log of a round: started, one rating per pair when the round ended, finished.
pub fn round_events(run: Uid, round: &MatchRound) -> Vec<RunEvent> {
    let end = round.elapsed_ms;
    let mut kinds = vec![(None, EventKind::RunStarted, 0)];
    kinds.extend(
        round
            .pairs
            .iter()
            .map(|p| (Some(p.item), EventKind::ItemRated(rating_of(p)), end)),
    );
    kinds.push((None, EventKind::RunFinished, end));
    kinds
        .into_iter()
        .enumerate()
        .map(|(seq, (item, kind, t_ms))| RunEvent {
            run,
            seq: seq as u32,
            t_ms,
            item,
            kind,
        })
        .collect()
}

/// The run a round is stored as: mode `match`, practice only, its queue the round's items.
pub fn round_run(uid: Uid, round: &MatchRound, started: UnixMs) -> Run {
    let mut plan = plan_sequential();
    plan.requeue_again = false;
    Run {
        uid,
        mode: RunMode::Match,
        plan,
        queue: round.pairs.iter().map(|p| p.item).collect(),
        state: RunState::Finished,
        started_at: Some(started),
    }
}

/// Store a finished round as one run that started at `started` (wall clock). Returns its identity.
pub fn record_round(
    conn: &Connection,
    round: &MatchRound,
    started: UnixMs,
    ids: IdSource,
) -> Result<Uid, ServiceError> {
    let uid = compose_ulid(ids.now_ms, ids.random);
    let run = round_run(uid, round, started);
    let tx = conn
        .unchecked_transaction()
        .map_err(|e| ServiceError::Store(sql_err(e)))?;
    insert_run(&tx, &run).map_err(ServiceError::Store)?;
    append_events(&tx, &round_events(uid, round)).map_err(ServiceError::Store)?;
    tx.commit().map_err(|e| ServiceError::Store(sql_err(e)))?;
    Ok(uid)
}
