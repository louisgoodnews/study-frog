//! Validation of a format mix and its resolution into exact per-format counts.

use super::plan::plan_total;
use super::types::{ExamFormatMix, FormatPlan, MAX_EXAM_QUESTIONS, MixMode};

/// Validate a user-configured [`ExamFormatMix`].
pub fn validate_format_mix(mix: &ExamFormatMix) -> Result<(), String> {
    if !mix.formats.iter().any(|a| a.enabled) {
        return Err("Select at least one item format.".to_owned());
    }
    match mix.mode {
        MixMode::Counts => {
            let sum: u128 = mix
                .formats
                .iter()
                .filter(|a| a.enabled)
                .map(|a| a.value as u128)
                .sum();
            if sum == 0 {
                return Err("Set at least 1 question across the selected formats.".to_owned());
            }
            if sum > MAX_EXAM_QUESTIONS as u128 {
                return Err(format!(
                    "Total questions must be at most {MAX_EXAM_QUESTIONS}."
                ));
            }
        }
        MixMode::Weights => {
            if mix.total_questions == 0 || mix.total_questions > MAX_EXAM_QUESTIONS {
                return Err(format!(
                    "Total questions must be between 1 and {MAX_EXAM_QUESTIONS}."
                ));
            }
            if mix.formats.iter().any(|a| a.enabled && a.value == 0) {
                return Err("Every enabled format needs a weight of at least 1.".to_owned());
            }
            let wsum: u128 = mix
                .formats
                .iter()
                .filter(|a| a.enabled)
                .map(|a| a.value as u128)
                .sum();
            if wsum == 0 {
                return Err("Set a positive weight for at least one format.".to_owned());
            }
        }
    }
    Ok(())
}

/// Resolve `mix` into exact per-format counts using Hamilton's largest-remainder method for weights.
pub fn resolve_format_plan(mix: &ExamFormatMix) -> Result<FormatPlan, String> {
    validate_format_mix(mix)?;
    let mut plan = FormatPlan::default();
    if mix.mode == MixMode::Counts {
        for (i, a) in mix.formats.iter().enumerate() {
            plan.counts[i] = if a.enabled { a.value } else { 0 };
        }
        return Ok(plan);
    }
    let total = mix.total_questions;
    let enabled: Vec<(usize, usize)> = mix
        .formats
        .iter()
        .enumerate()
        .filter(|(_, a)| a.enabled)
        .map(|(i, a)| (i, a.value))
        .collect();
    let wsum: u128 = enabled.iter().map(|&(_, w)| w as u128).sum();
    let mut rems: Vec<(usize, u128)> = Vec::with_capacity(enabled.len());
    for &(i, w) in &enabled {
        let num = (w as u128) * (total as u128);
        plan.counts[i] = (num / wsum) as usize;
        rems.push((i, num % wsum));
    }
    rems.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let leftover = total.saturating_sub(plan_total(&plan));
    for (i, _) in rems.into_iter().take(leftover) {
        plan.counts[i] += 1;
    }
    if total >= enabled.len() {
        ensure_each_enabled_has_one(&mut plan, &enabled);
    }
    Ok(plan)
}

/// Give every enabled format at least one question, taken from the largest count still above one.
fn ensure_each_enabled_has_one(plan: &mut FormatPlan, enabled: &[(usize, usize)]) {
    for &(i, _) in enabled {
        if plan.counts[i] == 0
            && let Some(&(donor, _)) = enabled.iter().max_by_key(|&&(j, _)| plan.counts[j])
            && plan.counts[donor] > 1
        {
            plan.counts[donor] -= 1;
            plan.counts[i] = 1;
        }
    }
}
