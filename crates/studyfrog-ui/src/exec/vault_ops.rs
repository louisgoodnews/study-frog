//! Vault-level effects at the executor: saving the app settings, opening a vault, counting a run's
//! preview and the global item search.
use crate::chrome::{ChromeMsg, MAX_RESULTS};
use crate::exec::Worker;
use crate::msg::{Msg, MsgRehearsal, MsgVault};
#[rustfmt::skip]
use studyfrog_core::{plan::RunPlan, run::RunMode, settings::AppSettings, time::UnixMs, uid::Uid};
use studyfrog_rehearsal::queue::candidate::budget_unlimited;
use studyfrog_service::queue::{NewRun, preview_queue};
use studyfrog_service::session::{current_settings, open_vault};
use studyfrog_service::timezone::local_day_window;
use studyfrog_store::app_config::write_app_settings;
use studyfrog_store::overview::search_items;

/// Write the app settings to the config directory, or do nothing when no home directory is known.
pub(super) fn save_settings(w: &Worker, settings: &AppSettings) -> Msg {
    let result = match &w.config_dir {
        Some(dir) => write_app_settings(dir, settings).map_err(|e| e.to_string()),
        None => Ok(()),
    };
    Msg::Vault(MsgVault::AppSettingsSaved(result))
}

/// Open the vault at `path` and keep its session on the worker. Returns the vault info or the failure.
pub(super) fn open(w: &mut Worker, path: &str) -> Msg {
    match open_vault(path) {
        Ok((session, info)) => {
            w.session = Some(session);
            Msg::Vault(MsgVault::VaultOpened(Ok(info)))
        }
        Err(e) => Msg::Vault(MsgVault::VaultOpened(Err(e.to_string()))),
    }
}

/// Count the items a run would contain. Daily limits count from the start of the local day.
pub(super) fn preview(w: &Worker, plan: RunPlan, mode: RunMode, now_ns: i64) -> Msg {
    let Some(session) = &w.session else {
        return Msg::Rehearsal(MsgRehearsal::PreviewReady(Err(crate::view::help::tr(
            "ui-exec-no-vault",
        ))));
    };
    let now_ms = now_ns / 1_000_000;
    let day = local_day_window(UnixMs(now_ms));
    let req = NewRun {
        plan,
        mode,
        uid: Uid(0),
        now: UnixMs(now_ms),
        day,
        global_budget: budget_unlimited(),
    };
    Msg::Rehearsal(MsgRehearsal::PreviewReady(
        preview_queue(&session.conn, req, &current_settings(session)).map_err(|e| e.to_string()),
    ))
}

/// Find items by title for the global search.
pub(super) fn search(w: &Worker, query: String) -> Msg {
    let result = match &w.session {
        Some(s) => search_items(&s.conn, &query, MAX_RESULTS).map_err(|e| e.to_string()),
        None => Ok(Vec::new()),
    };
    Msg::Chrome(ChromeMsg::SearchResults(query, result))
}
