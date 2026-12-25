//! The classroom work that needs the vault or a model: storing an answer, creating a session, and
//! running one model turn on a session.

use studyfrog_agent::provider::Provider;
use studyfrog_core::classroom::Participant;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::agent::Ask;
use studyfrog_service::classroom_context::Lecture;
use studyfrog_service::classroom_model::{Model, provider_model};
use studyfrog_service::classroom_submit::turn_in as submit_answer;
use studyfrog_service::classroom_turns::start_session;
use studyfrog_service::create::fresh_id_source;
use studyfrog_service::session::{ServiceError, VaultSession};

use super::now_ms_u64;
use crate::exec::Worker;
use crate::view::help::tr;

/// Stores a turned-in answer. No model is called, so this works in a build without a network.
pub(super) fn turn_in(
    lecture: &Lecture<'_>,
    now_ms: i64,
    assignment: Uid,
    submitter: usize,
    text: &str,
) -> Result<(), String> {
    submit_answer(lecture, UnixMs(now_ms), assignment, submitter, text)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Creates the session. Its id is known only once it is stored.
pub(super) fn start(
    vault: &VaultSession,
    now_ms: i64,
    title: &str,
    sources: &[studyfrog_core::classroom::SourceRef],
    participants: Vec<Participant>,
) -> (Option<Uid>, Result<(), String>) {
    let made = fresh_id_source(now_ms_u64(now_ms))
        .and_then(|ids| start_session(vault, ids, title, sources, participants));
    match made {
        Ok(id) => (Some(id), Ok(())),
        Err(e) => (None, Err(e.to_string())),
    }
}

/// Runs one model turn on the session `id` through `act`. The model is built from the worker's
/// transport and config folder; a build without a network or without a config folder is refused here.
pub(super) fn turn(
    w: &Worker,
    id: Uid,
    provider: &Provider,
    now_ms: i64,
    act: impl FnOnce(&Lecture<'_>, &mut Model<'_>, UnixMs) -> Result<(), ServiceError>,
) -> Result<(), String> {
    let vault = w
        .session
        .as_ref()
        .ok_or_else(|| tr("ui-agent-classroom-saved-need-vault"))?;
    let transport = w.transport.ok_or_else(|| tr("ui-exec-no-network"))?;
    let config_dir = w
        .config_dir
        .clone()
        .ok_or_else(|| tr("ui-exec-no-config-dir"))?;
    let log_dir = w.state_dir.clone();
    let ctx = Ask {
        config_dir: &config_dir,
        log_dir: log_dir.as_deref(),
        now_ms,
    };
    let mut model = provider_model(transport, provider, ctx);
    let lecture = Lecture {
        vault,
        provider,
        id,
    };
    act(&lecture, &mut model, UnixMs(now_ms)).map_err(|e| e.to_string())
}
