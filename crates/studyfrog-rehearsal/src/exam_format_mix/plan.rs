//! Default mix, plan count helpers and the legacy 40/30/30 plan.

use crate::exam_format::{ALL_EXAM_FORMATS, ExamItemFormat, format_index};

use super::types::{DEFAULT_EXAM_QUESTIONS, ExamFormatMix, FormatAllocation, FormatPlan, MixMode};

/// Sensible default format mix: all 6 formats enabled, 10 questions total.
pub fn default_format_mix() -> ExamFormatMix {
    let weights = [3, 1, 1, 1, 2, 2];
    let formats = [0, 1, 2, 3, 4, 5].map(|i| FormatAllocation {
        format: ALL_EXAM_FORMATS[i],
        enabled: true,
        value: weights[i],
    });
    ExamFormatMix {
        mode: MixMode::Weights,
        total_questions: DEFAULT_EXAM_QUESTIONS,
        formats,
    }
}

/// Read the planned count for `format` from `plan`.
pub fn plan_count(plan: &FormatPlan, format: ExamItemFormat) -> usize {
    plan.counts[format_index(format)]
}

/// Set the planned count for `format` inside `plan`.
pub fn set_plan_count(plan: &mut FormatPlan, format: ExamItemFormat, count: usize) {
    plan.counts[format_index(format)] = count;
}

/// Sum of all format counts in `plan`.
pub fn plan_total(plan: &FormatPlan) -> usize {
    plan.counts.iter().sum()
}

/// Total questions implied by `mix` (sum of enabled counts in Counts mode, or `total_questions` in Weights mode).
pub fn resolved_mix_total(mix: &ExamFormatMix) -> usize {
    match mix.mode {
        MixMode::Counts => mix
            .formats
            .iter()
            .filter(|a| a.enabled)
            .fold(0usize, |acc, a| acc.saturating_add(a.value)),
        MixMode::Weights => mix.total_questions,
    }
}

/// Legacy 40/30/30 plan across OpenQuestion, CaseScenario, and Calculation.
pub fn legacy_plan(total: usize) -> FormatPlan {
    let mut recall = (total as f64 * 0.4).round() as usize;
    let mut case = (total as f64 * 0.3).round() as usize;
    let mut calc = total.saturating_sub(recall + case);
    if total >= 3 {
        for slot in [&mut recall, &mut case, &mut calc] {
            if *slot == 0 {
                *slot = 1;
            }
        }
        let over = (recall + case + calc).saturating_sub(total);
        recall = recall.saturating_sub(over);
    }
    let mut out = FormatPlan::default();
    set_plan_count(&mut out, ExamItemFormat::OpenQuestion, recall);
    set_plan_count(&mut out, ExamItemFormat::CaseScenario, case);
    set_plan_count(&mut out, ExamItemFormat::Calculation, calc);
    out
}
