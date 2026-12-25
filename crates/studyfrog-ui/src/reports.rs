//! The reports screen's update logic. Pure.
use crate::effect::EffectReports;

use studyfrog_service::reports::ReportBundle;

use crate::effect::Effect;
use crate::model::ui_language::{label, label_args};
use crate::state::{Notice, NoticeKind, State};

/// Keep the reports; a failure is reported and the previous reports stay.
pub fn built(state: &mut State, result: Result<Box<ReportBundle>, String>) -> Vec<Effect> {
    match result {
        Ok(reports) => state.reports = Some(*reports),
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(&state.lang, "reports-compute-failed", &[("error", &e)]),
            });
        }
    }
    Vec::new()
}

/// Go to the rehearsal screen and start a practice run of `items`, unless a run is on.
pub fn drill(state: &mut State, items: Vec<studyfrog_core::uid::Uid>) -> Vec<Effect> {
    if state.rehearse.run.is_some() || state.rehearse.starting {
        state.notice = Some(Notice {
            kind: NoticeKind::Error,
            text: label(&state.lang, "reports-drill-busy").into_owned(),
        });
        return Vec::new();
    }
    let mut effects = crate::nav::navigate_in_place(state, crate::state::Screen::Rehearse);
    state.rehearse.starting = true;
    effects.push(Effect::Library(crate::library_bulk::LibraryEffect::Drill(
        items,
    )));
    effects
}

/// The desired retention was written: keep the refreshed vault, say so and compute the reports again.
pub fn retention_applied(
    state: &mut State,
    result: Result<Box<crate::state::VaultInfo>, String>,
) -> Vec<Effect> {
    match result {
        Ok(info) => {
            state.vault = Some(*info);
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: label(&state.lang, "reports-retention-updated").into_owned(),
            });
            vec![Effect::Reports(EffectReports::BuildReports)]
        }
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(
                    &state.lang,
                    "reports-retention-update-failed",
                    &[("error", &e)],
                ),
            });
            Vec::new()
        }
    }
}
