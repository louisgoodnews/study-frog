use super::*;
use crate::model::ui_language::label_args;

/// Applies one explorer message to the state in place and returns its effects.
pub fn apply(state: &mut State, msg: ExplorerMsg) -> Vec<Effect> {
    match msg {
        ExplorerMsg::Mode(mode) => state.explorer.mode = mode,
        ExplorerMsg::Pause(uid) => {
            let status = Some(studyfrog_core::status::Status::Paused);
            let fx = crate::library_bulk::LibraryEffect::SetStatus(uid, status);
            return vec![Effect::Library(fx)];
        }
        ExplorerMsg::ApplyRetention(folder, permille) => {
            let fx = crate::library_bulk::LibraryEffect::ApplyRetention(folder, permille);
            return vec![Effect::Library(fx)];
        }
        ExplorerMsg::Horizon(days) => state.explorer.horizon = days,
        ExplorerMsg::Minutes(on) => state.explorer.minutes = on,
        ExplorerMsg::MinBucket(n) => state.explorer.min_bucket = n,
        ExplorerMsg::Tab(tab) => {
            state.explorer.tab = tab;
            if tab == ReportTab::Bio {
                state.bio.loaded = true;
                return vec![Effect::Browse(crate::effect::EffectBrowse::LoadBio)];
            }
        }
        ExplorerMsg::Open(scope) => {
            let period = state.explorer.period;
            return ask(state, scope, period);
        }
        ExplorerMsg::Period(period) => {
            let scope = state.explorer.scope.clone();
            return ask(state, scope, period);
        }
        ExplorerMsg::Loaded(Ok(data)) => state.explorer.data = Some(data),
        ExplorerMsg::Loaded(Err(e)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(&state.lang, "reports-exp-compute-failed", &[("error", &e)]),
            });
        }
        ExplorerMsg::Drill(_) | ExplorerMsg::RetentionApplied(_) => {}
    }
    Vec::new()
}
