//! Results of work done for a run after the fact: answer comparisons and changed ratings. Applied in place.
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::session::current_item;

use crate::effect::{Effect, EffectReports};
use crate::model::ui_language::label_args;
use crate::run_state::{RunView, Scored};
use crate::state::{Notice, NoticeKind, State};

/// Shows `text` as an error notice.
fn set_error(state: &mut State, text: impl Into<String>) {
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text: text.into(),
    });
}

/// Replaces the run's view with `f` of it, when a run is on screen.
fn with_run(state: &mut State, f: impl FnOnce(RunView) -> RunView) {
    state.rehearse.run = state.rehearse.run.take().map(f);
}

/// Keep the score if it is for the item now on screen; a late answer for an item already rated is
/// dropped. A failure is reported but never blocks rating: the user can always rate by hand.
pub fn answer_scored(state: &mut State, uid: Uid, result: Result<Scored, String>) -> Vec<Effect> {
    if state
        .rehearse
        .run
        .as_ref()
        .is_some_and(crate::exam_ui::is_exam)
    {
        return score_arrived(state, uid, result);
    }
    let current = state
        .rehearse
        .run
        .as_ref()
        .and_then(|r| current_item(&r.session));
    if current != Some(uid) {
        return Vec::new();
    }
    match result {
        Ok(scored) => {
            if let Some(run) = &mut state.rehearse.run {
                run.scores.insert(uid, scored.clone());
                run.scored = Some(scored);
            }
            Vec::new()
        }
        Err(e) => {
            let text = label_args(&state.lang, "ui-misc-run-compare-failed", &[("error", &e)]);
            set_error(state, text);
            Vec::new()
        }
    }
}

/// A comparison arrived for an exam answer (any item: the exam has moved on by then).
fn score_arrived(state: &mut State, uid: Uid, result: Result<Scored, String>) -> Vec<Effect> {
    let mut effects = Vec::new();
    if let Err(e) = &result {
        let text = label_args(
            &state.lang,
            "ui-misc-run-exam-compare-failed",
            &[("error", e)],
        );
        set_error(state, text);
    }
    if let Some(run) = &mut state.rehearse.run {
        match result {
            Ok(scored) => {
                run.scores.insert(uid, scored);
            }
            Err(_) => {
                run.exam.unscored.insert(uid);
            }
        }
        effects.extend(crate::exam_ui::grade_when_ready(run));
    }
    effects
}

/// A rating was replaced (or not): remember it for the review, and check achievements again.
pub fn rerated(state: &mut State, uid: Uid, result: Result<(), String>) -> Vec<Effect> {
    match result {
        Ok(()) => {
            with_run(state, |mut r| {
                r.applied.insert(uid);
                r
            });
            vec![Effect::Reports(EffectReports::CheckAchievements)]
        }
        Err(e) => {
            let text = label_args(&state.lang, "ui-misc-run-rerate-failed", &[("error", &e)]);
            set_error(state, text);
            Vec::new()
        }
    }
}

/// The end-of-run format suggestion arrived. It is kept only for the run that is on screen.
pub fn suggestion_arrived(
    state: &mut State,
    run_uid: Uid,
    result: Result<Option<studyfrog_service::format_suggest_run::RunSuggestion>, String>,
) -> Vec<Effect> {
    let same_run = state
        .rehearse
        .run
        .as_ref()
        .is_some_and(|r| r.session.run.uid == run_uid);
    if !same_run {
        return Vec::new();
    }
    match result {
        Ok(suggestion) => with_run(state, |mut r| {
            r.format_suggestion = suggestion;
            r
        }),
        Err(e) => {
            let text = label_args(
                &state.lang,
                "ui-misc-run-format-fit-failed",
                &[("error", &e)],
            );
            set_error(state, text);
        }
    }
    Vec::new()
}
