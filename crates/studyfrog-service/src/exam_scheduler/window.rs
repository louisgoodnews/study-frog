//! Estimating the preparation window of an exam from what the targets already know.

use studyfrog_calendar::exam_plan::ExamTarget;
use studyfrog_calendar::exam_schedule::ExamSchedItem;
use studyfrog_calendar::exam_window::{ExamPrepStats, ProposedWindow, propose_prep_weeks};
use studyfrog_core::civil::Date;
use studyfrog_core::time::UnixMs;

use crate::session::{ServiceError, VaultSession};

use super::targets::resolve_target_items;

/// Compute `ExamPrepStats` and propose an evidence-based preparation window in weeks.
pub fn estimate_exam_window(
    session: &VaultSession,
    targets: &[ExamTarget],
    today: Date,
    exam_date: Date,
    daily_capacity: usize,
    now: UnixMs,
) -> Result<ProposedWindow, ServiceError> {
    let items = resolve_target_items(session, targets, now)?;
    let total_items = items.len();
    if total_items == 0 {
        let stats = ExamPrepStats {
            total_items: 0,
            new_items: 0,
            avg_familiarity: 0.0,
            avg_stability_days: 0.0,
            recent_accuracy: 1.0,
            lapse_rate: 0.0,
            daily_capacity,
        };
        return Ok(propose_prep_weeks(&stats, today, exam_date));
    }
    let new_items = items.iter().filter(|i| i.is_new).count();
    let studied: Vec<&ExamSchedItem> = items.iter().filter(|i| !i.is_new).collect();
    let avg_familiarity = if studied.is_empty() {
        0.0
    } else {
        studied.iter().map(|i| i.familiarity).sum::<f32>() / studied.len() as f32
    };
    let avg_stability_days = if studied.is_empty() {
        0.0
    } else {
        studied.iter().map(|i| i.stability_days).sum::<f32>() / studied.len() as f32
    };
    let weak_count = studied.iter().filter(|i| i.familiarity < 0.45).count();
    let lapse_rate = weak_count as f32 / total_items as f32;
    let recent_accuracy = (0.55 + 0.40 * avg_familiarity).clamp(0.45, 0.98);

    let stats = ExamPrepStats {
        total_items,
        new_items,
        avg_familiarity,
        avg_stability_days,
        recent_accuracy,
        lapse_rate,
        daily_capacity,
    };
    Ok(propose_prep_weeks(&stats, today, exam_date))
}
