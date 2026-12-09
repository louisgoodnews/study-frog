//! Exam Scheduler update handler (EPIC-076, STORY-0248). `apply` changes the state in place and returns the
//! effects; `update` keeps the by-value entry point for the callers that are not converted yet.

use studyfrog_calendar::exam_plan::ExamTarget;
use studyfrog_calendar::exam_schedule::ExamScheduleOutput;
use studyfrog_calendar::exam_window::ProposedWindow;
use studyfrog_core::civil::Date;

use crate::effect::{Effect, EffectPlanner};
use crate::planner::exam_sched::{
    ExamSchedEffect, ExamSchedForm, ExamSchedMsg, build_plan_from_form, form_from, form_new,
    preview_effect, toggle_target,
};
use crate::state::State;

/// Wraps one exam scheduler effect as the list of app effects it produces.
fn fx(e: ExamSchedEffect) -> Vec<Effect> {
    vec![Effect::Planner(EffectPlanner::ExamSched(e))]
}

/// Sets the open form (`None` closes it) and returns `effects`.
fn set_form(state: &mut State, form: Option<ExamSchedForm>, effects: Vec<Effect>) -> Vec<Effect> {
    state.planner.exam_form = form;
    effects
}

/// Stores `error` on the open form, when a form is open.
fn set_error(state: &mut State, error: String) {
    if let Some(f) = state.planner.exam_form.as_mut() {
        f.error = Some(error);
    }
}

/// Stores the proposed window and the preview on the open form, and clears its error.
fn preview_ready(state: &mut State, prop: Option<ProposedWindow>, out: ExamScheduleOutput) {
    if let Some(f) = state.planner.exam_form.as_mut() {
        if let Some(pr) = prop {
            f.proposed = Some(pr);
        }
        f.preview = Some(out);
        f.error = None;
    }
}

/// Validates the open form. A valid form asks to be saved; an invalid one keeps its error.
fn apply_form(state: &mut State, today: Date) -> Vec<Effect> {
    let Some(f) = state.planner.exam_form.as_ref() else {
        return Vec::new();
    };
    match build_plan_from_form(f, today) {
        Ok(plan) => fx(ExamSchedEffect::SavePlan(plan)),
        Err(e) => {
            set_error(state, e);
            Vec::new()
        }
    }
}

/// Applies one field edit to the open form. Returns whether the preview must be recomputed.
fn edit_field(f: &mut ExamSchedForm, msg: ExamSchedMsg) -> bool {
    match msg {
        ExamSchedMsg::SetTitle(t) => {
            f.title = t;
            false
        }
        ExamSchedMsg::SetDate(d) => {
            f.exam_date = d;
            true
        }
        ExamSchedMsg::SetUseProposed(u) => {
            f.use_proposed = u;
            true
        }
        ExamSchedMsg::SetCustomWeeks(w) => {
            f.custom_weeks = w;
            true
        }
        ExamSchedMsg::ToggleStack(s) => {
            toggle_target(&mut f.targets, ExamTarget::Stack(s));
            true
        }
        ExamSchedMsg::ToggleItem(u) => {
            toggle_target(&mut f.targets, ExamTarget::Item(u));
            true
        }
        ExamSchedMsg::RefreshPreview => true,
        _ => false,
    }
}

/// Edits the open form (if any), and asks for a preview when the edit changes what it shows.
fn edit_form(state: &mut State, msg: ExamSchedMsg) -> Vec<Effect> {
    let mut want_preview = false;
    if let Some(f) = state.planner.exam_form.as_mut() {
        f.error = None;
        want_preview = edit_field(f, msg);
    }
    match state.planner.exam_form.as_ref() {
        Some(f) if want_preview => preview_effect(f).into_iter().collect(),
        _ => Vec::new(),
    }
}

/// Pure update handler for `ExamSchedMsg`, applied to the state in place. Returns the effects.
pub fn apply(state: &mut State, msg: ExamSchedMsg) -> Vec<Effect> {
    let today = state.planner.today;
    match msg {
        ExamSchedMsg::OpenNew => set_form(state, Some(form_new(today)), Vec::new()),
        ExamSchedMsg::OpenEdit(id) => {
            let form = state
                .planner
                .exam_plans
                .iter()
                .find(|e| e.id == id)
                .map(form_from);
            let effects = form.as_ref().and_then(preview_effect).into_iter().collect();
            set_form(state, form, effects)
        }
        ExamSchedMsg::Close => set_form(state, None, Vec::new()),
        ExamSchedMsg::PlansLoaded(Ok(plans)) | ExamSchedMsg::Saved(Ok(plans)) => {
            state.planner.exam_plans = plans;
            set_form(state, None, Vec::new())
        }
        ExamSchedMsg::PlansLoaded(Err(e))
        | ExamSchedMsg::Saved(Err(e))
        | ExamSchedMsg::PreviewReady(Err(e)) => {
            set_error(state, e);
            Vec::new()
        }
        ExamSchedMsg::PreviewReady(Ok((prop, out))) => {
            preview_ready(state, prop, out);
            Vec::new()
        }
        ExamSchedMsg::Rebalance(id) => fx(ExamSchedEffect::RebalancePlan(id)),
        ExamSchedMsg::Delete(id) => fx(ExamSchedEffect::DeletePlan(id)),
        ExamSchedMsg::RehearseBlock(uids) => fx(ExamSchedEffect::StartExamRun(uids)),
        ExamSchedMsg::Apply => apply_form(state, today),
        other => edit_form(state, other),
    }
}

/// Pure update handler for `ExamSchedMsg`, by value. Kept for the callers not yet converted to `apply`.
pub fn update(mut state: State, msg: ExamSchedMsg) -> (State, Vec<Effect>) {
    let effects = apply(&mut state, msg);
    (state, effects)
}
