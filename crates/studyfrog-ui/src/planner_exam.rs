//! Exam Scheduler UI state, messages, effects, and pure update logic (EPIC-076, STORY-0248).
//!
//! Complies with Invariant P1: zero inherent impl blocks; all logic in free functions.

use studyfrog_calendar::exam_plan::{ExamPlan, ExamTarget};
use studyfrog_calendar::exam_schedule::ExamScheduleOutput;
use studyfrog_calendar::exam_window::ProposedWindow;
use studyfrog_core::civil::Date;
use studyfrog_core::uid::Uid;

use crate::effect::Effect;
use crate::state::State;

#[path = "planner_exam_update.rs"]
mod update_impl;

#[path = "planner_exam_form.rs"]
mod form;
use form::{build_plan_from_form, preview_effect, toggle_target};
pub use form::{form_from, form_new};

/// Form state for creating or editing an exam schedule plan.
#[derive(Debug, Clone, PartialEq)]
pub struct ExamSchedForm {
    /// Existing plan ID when editing, or `None` for a new exam plan.
    pub editing: Option<Uid>,
    /// Exam title.
    pub title: String,
    /// Target exam date (`YYYY-MM-DD`).
    pub exam_date: String,
    /// `true` = StudyFrog-proposed week window; `false` = user-set weeks.
    pub use_proposed: bool,
    /// User-set preparation window in weeks (when `use_proposed == false`).
    pub custom_weeks: String,
    /// Latest StudyFrog-proposed window and factor reasons.
    pub proposed: Option<ProposedWindow>,
    /// Attached stacks and individual items.
    pub targets: Vec<ExamTarget>,
    /// Live preview of generated daily blocks and warnings.
    pub preview: Option<ExamScheduleOutput>,
    /// Validation or persistence error message.
    pub error: Option<String>,
}

/// Messages emitted by the Exam Scheduler UI and worker.
#[derive(Debug, Clone, PartialEq)]
pub enum ExamSchedMsg {
    /// Open form for a new exam plan.
    OpenNew,
    /// Open form for an existing exam plan.
    OpenEdit(Uid),
    /// Close the Exam Scheduler form without saving.
    Close,
    /// Edit exam title.
    SetTitle(String),
    /// Edit exam target date (`YYYY-MM-DD`).
    SetDate(String),
    /// Toggle between StudyFrog-proposed (`true`) and Custom weeks (`false`).
    SetUseProposed(bool),
    /// Edit custom preparation window in weeks.
    SetCustomWeeks(String),
    /// Attach or detach a stack folder.
    ToggleStack(String),
    /// Attach or detach an individual item.
    ToggleItem(Uid),
    /// Recompute proposed window and workload preview on the worker.
    RefreshPreview,
    /// Apply and persist the exam plan and generated blocks.
    Apply,
    /// Re-balance an existing persisted exam plan from today forward.
    Rebalance(Uid),
    /// Delete a persisted exam plan.
    Delete(Uid),
    /// Worker reply with all persisted exam plans.
    PlansLoaded(Result<Vec<ExamPlan>, String>),
    /// Worker reply with computed proposed window and preview blocks.
    PreviewReady(Result<(Option<ProposedWindow>, ExamScheduleOutput), String>),
    /// Worker reply after saving, re-balancing, or deleting an exam plan.
    Saved(Result<Vec<ExamPlan>, String>),
    /// Launch a one-click rehearsal run for a scheduled exam block's items.
    RehearseBlock(Vec<Uid>),
}

/// Side effects requested by the Exam Scheduler.
#[derive(Debug, Clone, PartialEq)]
pub enum ExamSchedEffect {
    /// Load all persisted exam plans from SQLite.
    LoadPlans,
    /// Estimate proposed window (when requested) and preview daily schedule blocks.
    Preview {
        /// Attached stacks and items.
        targets: Vec<ExamTarget>,
        /// Target exam date.
        exam_date: Date,
        /// `None` = use StudyFrog proposal; `Some(w)` = user-set weeks.
        custom_weeks: Option<u16>,
    },
    /// Validate, generate schedule blocks, and persist an exam plan.
    SavePlan(ExamPlan),
    /// Re-balance an existing exam plan from today forward.
    RebalancePlan(Uid),
    /// Delete an exam plan by ID.
    DeletePlan(Uid),
    /// Start a practice rehearsal drill for `item_uids`.
    StartExamRun(Vec<Uid>),
}

/// Pure update handler for `ExamSchedMsg`, applied in place.
pub fn update(state: &mut State, msg: ExamSchedMsg) -> Vec<Effect> {
    update_impl::apply(state, msg)
}
