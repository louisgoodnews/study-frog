//! "Open logs folder" in Settings > Data (STORY-0122): ask the worker to show the folder in the
//! system's file manager, and say so, or why not. Pure.

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::notify::NotifyEffect;
use crate::state::{Notice, NoticeKind, State};

/// Messages about the logs folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogsMsg {
    /// Show the logs folder.
    Open,
    /// The file manager was started for this folder, or why not.
    Opened(Result<String, String>),
}

/// Handle a message; the state is changed in place.
pub fn update(state: &mut State, msg: LogsMsg) -> Vec<Effect> {
    match msg {
        LogsMsg::Open => vec![Effect::Notifications(NotifyEffect::OpenLogs)],
        LogsMsg::Opened(result) => {
            let (kind, text) = match result {
                Ok(dir) => (
                    NoticeKind::Info,
                    label_args(&state.lang, "ui-settings-logs-opened", &[("dir", &dir)]),
                ),
                Err(e) => (
                    NoticeKind::Error,
                    label_args(
                        &state.lang,
                        "ui-settings-logs-open-failed",
                        &[("error", &e)],
                    ),
                ),
            };
            state.notice = Some(Notice { kind, text });
            Vec::new()
        }
    }
}
