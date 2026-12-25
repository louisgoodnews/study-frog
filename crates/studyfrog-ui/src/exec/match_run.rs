//! Match Mode effects at the executor: loading the pairs and entries of a stack, and storing a
//! finished round as a run.
use studyfrog_core::time::UnixMs;

use crate::exec::Worker;
use crate::msg::Msg;

/// Perform one Match Mode effect: load the pairs or entries of a stack, or record a finished round.
pub(super) fn run_match(w: &Worker, effect: crate::match_ui::MatchEffect, now_ns: i64) -> Msg {
    let now = UnixMs(now_ns / 1_000_000);
    match effect {
        crate::match_ui::MatchEffect::LoadPairs {
            stack_folder,
            filter,
        } => {
            let req = studyfrog_service::match_pairs::MatchPairRequest {
                stack_folder,
                filter,
                now,
            };
            let res = match &w.session {
                Some(session) => studyfrog_service::match_pairs::load_match_pairs(session, &req)
                    .map(|pool| pool.pairs)
                    .map_err(|e| e.to_string()),
                None => Ok(Vec::new()),
            };
            Msg::Match(crate::match_ui::MatchMsg::PairsLoaded(res))
        }
        crate::match_ui::MatchEffect::LoadEntries {
            stack_folder,
            filter,
        } => {
            let req = studyfrog_service::match_pairs::MatchPairRequest {
                stack_folder,
                filter,
                now,
            };
            let res = match &w.session {
                Some(session) => {
                    studyfrog_service::match_entries::load_match_entries(session, &req)
                        .map(|pool| pool.entries)
                        .map_err(|e| e.to_string())
                }
                None => Ok(Vec::new()),
            };
            Msg::Match(crate::match_ui::MatchMsg::EntriesLoaded(res))
        }
        crate::match_ui::MatchEffect::RecordRound { round, started_ms } => {
            let res = match &w.session {
                Some(session) => record_match_round(session, &round, started_ms, now),
                None => Err(crate::view::help::tr("ui-exec-no-vault")),
            };
            Msg::Match(crate::match_ui::MatchMsg::RoundRecorded(res))
        }
    }
}

/// Store a finished match round as a run (STORY-0259).
fn record_match_round(
    session: &studyfrog_service::session::VaultSession,
    round: &studyfrog_service::match_run::MatchRound,
    started_ms: i64,
    now: UnixMs,
) -> Result<(), String> {
    let ids = studyfrog_service::create::fresh_id_source(now.0.max(0) as u64)
        .map_err(|e| e.to_string())?;
    studyfrog_service::match_run::record_round(&session.conn, round, UnixMs(started_ms), ids)
        .map(drop)
        .map_err(|e| e.to_string())
}
