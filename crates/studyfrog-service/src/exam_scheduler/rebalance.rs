//! Re-balancing a saved exam plan from today forward, and persisting the updated blocks.

use studyfrog_calendar::exam_plan::ExamPlan;
use studyfrog_calendar::exam_schedule::{ExamScheduleOutput, rebalance_exam_schedule};
use studyfrog_core::civil::Date;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::exam_plan::{load_exam_plan, save_exam_plan};

use crate::session::{ServiceError, VaultSession};

use super::targets::resolve_target_items;

/// Re-balance an existing `ExamPlan` from `today` forward and persist the updated blocks.
pub fn rebalance_and_save_exam_plan(
    session: &mut VaultSession,
    id: Uid,
    today: Date,
    daily_capacity: usize,
    now: UnixMs,
) -> Result<(ExamPlan, ExamScheduleOutput), ServiceError> {
    let mut plan = load_exam_plan(&session.conn, id)
        .map_err(ServiceError::Store)?
        .ok_or_else(|| ServiceError::Invalid("Exam plan not found.".to_owned()))?;
    let items = resolve_target_items(session, &plan.targets, now)?;
    let weeks = studyfrog_calendar::exam_plan::prep_window_weeks(&plan.window);
    let out = rebalance_exam_schedule(
        &plan.blocks,
        &items,
        today,
        plan.exam_date,
        weeks,
        daily_capacity,
    );
    plan.blocks = out.blocks.clone();
    plan.updated_ms = now.0;
    save_exam_plan(&mut session.conn, &plan).map_err(ServiceError::Store)?;
    Ok((plan, out))
}
