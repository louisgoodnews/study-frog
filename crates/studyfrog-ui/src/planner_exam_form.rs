//! Building the exam scheduler form: the defaults, loading a plan into the form, the preview, and the plan built from it.

use super::{ExamSchedEffect, ExamSchedForm};
use crate::effect::{Effect, EffectPlanner};
use studyfrog_calendar::exam_plan::{ExamPlan, ExamTarget, PrepWindow};
use studyfrog_calendar::exam_schedule::ExamScheduleOutput;
use studyfrog_calendar::exam_window::ProposedWindow;
use studyfrog_core::civil::{Date, add_days, format_date, parse_date};
use studyfrog_core::uid::Uid;

/// Create a fresh `ExamSchedForm` defaulting to 3 weeks ahead and Proposed mode.
pub fn form_new(today: Date) -> ExamSchedForm {
    let default_date = add_days(today, 21);
    ExamSchedForm {
        editing: None,
        title: String::new(),
        exam_date: format_date(default_date),
        use_proposed: true,
        custom_weeks: "3".to_owned(),
        proposed: None,
        targets: Vec::new(),
        preview: None,
        error: None,
    }
}

/// Populate an `ExamSchedForm` from an existing persisted `ExamPlan`.
pub fn form_from(plan: &ExamPlan) -> ExamSchedForm {
    let (use_proposed, custom_weeks, proposed) = match &plan.window {
        PrepWindow::UserWeeks(w) => (false, w.to_string(), None),
        PrepWindow::Proposed { weeks, reasons } => (
            true,
            weeks.to_string(),
            Some(ProposedWindow {
                weeks: *weeks,
                reasons: reasons.clone(),
            }),
        ),
    };
    ExamSchedForm {
        editing: Some(plan.id),
        title: plan.title.clone(),
        exam_date: format_date(plan.exam_date),
        use_proposed,
        custom_weeks,
        proposed,
        targets: plan.targets.clone(),
        preview: Some(ExamScheduleOutput {
            blocks: plan.blocks.clone(),
            warnings: Vec::new(),
        }),
        error: None,
    }
}

/// The effect that previews the exam plan, or none while the date or the custom weeks do not parse.
pub(super) fn preview_effect(f: &ExamSchedForm) -> Option<Effect> {
    let exam_date = parse_date(f.exam_date.trim())?;
    let custom_weeks = if f.use_proposed {
        None
    } else {
        Some(
            f.custom_weeks
                .trim()
                .parse::<u16>()
                .ok()
                .filter(|&w| w > 0)?,
        )
    };
    Some(Effect::Planner(EffectPlanner::ExamSched(
        ExamSchedEffect::Preview {
            targets: f.targets.clone(),
            exam_date,
            custom_weeks,
        },
    )))
}

/// Attach the target when it is absent, or detach it when present.
pub(super) fn toggle_target(targets: &mut Vec<ExamTarget>, target: ExamTarget) {
    if let Some(pos) = targets.iter().position(|t| *t == target) {
        targets.remove(pos);
    } else {
        targets.push(target);
    }
}

/// Validate the form and build the exam plan it describes, or say what is wrong with it.
pub(super) fn build_plan_from_form(f: &ExamSchedForm, today: Date) -> Result<ExamPlan, String> {
    if f.title.trim().is_empty() {
        return Err("Enter an exam title.".to_owned());
    }
    let exam_date = parse_date(f.exam_date.trim())
        .ok_or_else(|| "Date must look like 2026-12-20.".to_owned())?;
    let window = if f.use_proposed {
        let prop = f.proposed.clone().unwrap_or(ProposedWindow {
            weeks: 2,
            reasons: Vec::new(),
        });
        PrepWindow::Proposed {
            weeks: prop.weeks,
            reasons: prop.reasons,
        }
    } else {
        let w = f
            .custom_weeks
            .trim()
            .parse::<u16>()
            .ok()
            .filter(|&w| w > 0)
            .ok_or_else(|| "Preparation weeks must be a positive whole number.".to_owned())?;
        PrepWindow::UserWeeks(w)
    };
    let plan = ExamPlan {
        id: f.editing.unwrap_or(Uid(0)),
        title: f.title.trim().to_owned(),
        exam_date,
        window,
        targets: f.targets.clone(),
        blocks: Vec::new(),
        created_ms: 0,
        updated_ms: 0,
    };
    studyfrog_calendar::exam_plan::validate_exam_plan(&plan, today)?;
    Ok(plan)
}
