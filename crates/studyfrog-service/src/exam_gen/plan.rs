//! The arithmetic of an exam plan: splitting per-format counts across chunks, balancing, and what is missing.

use studyfrog_agent::exam_gen::FormatCounts;
use studyfrog_rehearsal::curriculum_build::{FormatPlan, GeneratedQuestion};
use studyfrog_rehearsal::exam_format::{ALL_EXAM_FORMATS, ExamItemFormat, format_index};

/// The per-format counts an agent prompt asks for, from a plan.
pub(super) fn to_agent_counts(p: FormatPlan) -> FormatCounts {
    FormatCounts {
        open_question: p.counts[format_index(ExamItemFormat::OpenQuestion)],
        fill_in_gaps: p.counts[format_index(ExamItemFormat::FillInGaps)],
        single_select: p.counts[format_index(ExamItemFormat::SingleSelect)],
        multiple_select: p.counts[format_index(ExamItemFormat::MultipleSelect)],
        calculation: p.counts[format_index(ExamItemFormat::Calculation)],
        case_scenario: p.counts[format_index(ExamItemFormat::CaseScenario)],
    }
}

/// Split `want` across `n` chunks as evenly as the counts allow, earlier chunks taking the remainder.
pub(super) fn per_chunk(want: FormatPlan, n: usize) -> Vec<FormatPlan> {
    if n == 0 {
        return Vec::new();
    }
    let share = |total: usize, i: usize| total / n + usize::from(i < total % n);
    (0..n)
        .map(|i| {
            let counts = std::array::from_fn(|slot| share(want.counts[slot], i));
            FormatPlan { counts }
        })
        .collect()
}

/// Keep the questions the plan still has room for, in order, and drop the rest.
pub(super) fn balance(qs: Vec<GeneratedQuestion>, want: FormatPlan) -> Vec<GeneratedQuestion> {
    let mut rem = want.counts;
    qs.into_iter()
        .filter(|q| {
            let idx = format_index(q.format);
            if rem[idx] > 0 {
                rem[idx] -= 1;
                true
            } else {
                false
            }
        })
        .collect()
}

/// How many questions of each format the list holds.
pub(super) fn counts_of(qs: &[GeneratedQuestion]) -> FormatPlan {
    let mut counts = [0; 6];
    for q in qs {
        counts[format_index(q.format)] += 1;
    }
    FormatPlan { counts }
}

/// The questions still missing from `chosen` to reach the plan `want`.
pub(super) fn missing_plan(want: FormatPlan, chosen: &[GeneratedQuestion]) -> FormatPlan {
    let have = counts_of(chosen);
    let mut counts = [0; 6];
    for fmt in ALL_EXAM_FORMATS {
        let i = format_index(fmt);
        counts[i] = want.counts[i].saturating_sub(have.counts[i]);
    }
    FormatPlan { counts }
}
