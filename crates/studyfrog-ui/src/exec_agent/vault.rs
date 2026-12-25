//! Assistant effects that read or write the open vault: applying accepted changes, exams and progress.
use studyfrog_agent::exam::ExamResult;
use studyfrog_agent::wiki::Change;
use studyfrog_core::time::UnixMs;
use studyfrog_service::agent_vault::{apply_changes, exam_items, record_exam};
use studyfrog_service::create::fresh_id_source;
use studyfrog_service::progress_prompt;
use studyfrog_service::progress_report::progress_metrics;
use studyfrog_service::session::vault_info;

use super::agent;
use crate::agent_types::AgentMsg;
use crate::exec::Worker;
use crate::msg::Msg;

/// Apply the accepted changes and report the refreshed vault.
pub fn apply(w: &mut Worker, changes: &[Change], now_ns: i64) -> Msg {
    let now_ms = now_ns / 1_000_000;
    let result = match &mut w.session {
        Some(s) => fresh_id_source(u64::try_from(now_ms).unwrap_or(0)).and_then(|ids| {
            let done = apply_changes(s, changes, ids, UnixMs(now_ms));
            vault_info(&s.root, &s.conn).map(|info| Box::new((done, info)))
        }),
        None => Err(studyfrog_service::session::ServiceError::Invalid(
            crate::view::help::tr("ui-exec-no-vault"),
        )),
    };
    agent(AgentMsg::ProposalApplied(result.map_err(|e| e.to_string())))
}

/// Choose the questions of an exam.
pub fn prepare_exam(w: &Worker, folders: &[String], count: usize) -> Msg {
    let result = match &w.session {
        Some(s) => exam_items(s, folders, count).map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    agent(AgentMsg::ExamPrepared(result))
}

/// Record exam verdicts as reviews.
pub fn record(w: &mut Worker, results: &[ExamResult], now_ns: i64) -> Msg {
    let result = match &mut w.session {
        Some(s) => record_exam(s, results, UnixMs(now_ns / 1_000_000)).map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    agent(AgentMsg::ExamRecorded(result))
}

/// The plain-language progress prompt, from the measured numbers of the open vault.
pub fn progress(w: &Worker, now_ns: i64) -> Msg {
    let result = match &w.session {
        Some(s) => progress_metrics(s, UnixMs(now_ns / 1_000_000))
            .map(|m| progress_prompt::prompt_of(&m))
            .map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    agent(AgentMsg::ProgressBuilt(result))
}
