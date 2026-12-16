//! Building the setup form from a plan and the plan from the form: the presets, validation and defaults.

use studyfrog_core::plan::{
    ItemFilter, RunPlan, plan_hardest, plan_sequential, plan_shuffled, plan_spaced, plan_stalest,
};
use studyfrog_core::run::RunMode;

use super::types::{Preset, SetupForm};

/// The form that shows an existing plan, in the given mode.
fn plan_to_form(plan: &RunPlan, mode: RunMode) -> SetupForm {
    SetupForm {
        mode,
        order: plan.order,
        effect: plan.effect,
        requeue_again: plan.requeue_again,
        shuffle: plan.shuffle,
        limit: plan.limit.map(|l| l.to_string()).unwrap_or_default(),
        kinds: plan.filter.kinds.clone(),
        stacks: plan.filter.stacks.clone(),
        tags: plan.filter.tags_any.join(", "),
        state: plan.filter.state,
        difficulty_on: plan.filter.difficulty.is_some(),
        diff_min: "1".to_owned(),
        diff_max: "10".to_owned(),
        fam_on: plan.filter.familiarity_below.is_some(),
        pacing: crate::setup_pacing::form_of(plan.pacing),
        fam_below: plan
            .filter
            .familiarity_below
            .map_or_else(|| "60".to_owned(), |f| format!("{}", (f * 100.0).round())),
        typed_sample: plan.typed_sample,
        cloze_only: plan.filter.cloze_only,
    }
}

/// The form for a preset; practice presets are practice-only, as documented in the rehearsal spec.
pub fn form_for_preset(preset: Preset, mode: RunMode) -> SetupForm {
    let mut plan = match preset {
        Preset::Spaced => plan_spaced(),
        Preset::EverythingInOrder => plan_sequential(),
        Preset::Shuffled => plan_shuffled(0),
        Preset::Hardest => plan_hardest(),
        Preset::Stalest => plan_stalest(),
    };
    if mode != RunMode::Exam {
        plan.requeue_again = true;
    }
    plan_to_form(&plan, mode)
}

impl Default for SetupForm {
    fn default() -> Self {
        form_for_preset(Preset::Spaced, RunMode::Flip)
    }
}

/// Validate the form and build the plan. `seed` drives shuffling.
pub fn plan_from_form(f: &SetupForm, seed: u64) -> Result<RunPlan, String> {
    let tags_any: Vec<String> = f
        .tags
        .split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect();
    let filter = ItemFilter {
        kinds: f.kinds.clone(),
        stacks: f.stacks.clone(),
        tags_any,
        state: f.state,
        difficulty: crate::setup_fam::difficulty(f)?,
        familiarity_below: crate::setup_fam::familiarity_bound(f)?,
        cloze_only: f.cloze_only,
    };
    let plan = RunPlan {
        order: f.order,
        filter,
        effect: f.effect,
        shuffle: f.shuffle,
        seed,
        limit: crate::setup_fam::limit(f)?,
        requeue_again: f.requeue_again,
        pacing: crate::setup_pacing::pacing_from(&f.pacing)?,
        typed_sample: (f.mode == RunMode::Answer)
            .then_some(f.typed_sample)
            .flatten(),
    };
    match f.mode {
        RunMode::Exam => studyfrog_core::exam::exam_plan(plan),
        _ => Ok(plan),
    }
}
