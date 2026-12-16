//! Previewing an exam plan's schedule blocks, and saving the plan with them.

use studyfrog_calendar::exam_plan::{ExamPlan, PrepWindow, validate_exam_plan};
use studyfrog_calendar::exam_schedule::{ExamScheduleOutput, build_exam_schedule};
use studyfrog_core::civil::Date;
use studyfrog_core::time::UnixMs;
use studyfrog_store::exam_plan::save_exam_plan;

use crate::session::{ServiceError, VaultSession};

use super::targets::resolve_target_items;
use super::window::estimate_exam_window;

/// Preview or build an `ExamPlan`'s schedule blocks without writing to SQLite.
pub fn preview_exam_plan(
    session: &VaultSession,
    plan: &ExamPlan,
    today: Date,
    daily_capacity: usize,
    now: UnixMs,
) -> Result<(ExamPlan, ExamScheduleOutput), ServiceError> {
    let items = resolve_target_items(session, &plan.targets, now)?;
    let window = match &plan.window {
        PrepWindow::UserWeeks(w) => PrepWindow::UserWeeks(*w),
        PrepWindow::Proposed { .. } => {
            let prop = estimate_exam_window(
                session,
                &plan.targets,
                today,
                plan.exam_date,
                daily_capacity,
                now,
            )?;
            PrepWindow::Proposed {
                weeks: prop.weeks,
                reasons: prop.reasons,
            }
        }
    };
    let weeks = studyfrog_calendar::exam_plan::prep_window_weeks(&window);
    let out = build_exam_schedule(&items, today, plan.exam_date, weeks, daily_capacity);
    let built = ExamPlan {
        window,
        blocks: out.blocks.clone(),
        ..plan.clone()
    };
    Ok((built, out))
}

/// Validate, generate schedule blocks, and persist an `ExamPlan` in SQLite.
pub fn save_and_apply_exam_plan(
    session: &mut VaultSession,
    plan: &ExamPlan,
    today: Date,
    daily_capacity: usize,
    now: UnixMs,
) -> Result<(ExamPlan, ExamScheduleOutput), ServiceError> {
    let (mut built, out) = preview_exam_plan(session, plan, today, daily_capacity, now)?;
    validate_exam_plan(&built, today).map_err(ServiceError::Invalid)?;
    if built.created_ms == 0 {
        built.created_ms = now.0;
    }
    built.updated_ms = now.0;
    save_exam_plan(&mut session.conn, &built).map_err(ServiceError::Store)?;
    Ok((built, out))
}
