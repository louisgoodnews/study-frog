//! Parts of the exam that fall short of the format plan, and the note that explains each shortfall.

use crate::exam_format::{ExamItemFormat, FormatPlan, plan_count, section_order};

use super::types::FormatShort;

/// The parts short of the plan, in `Part A`..`Part F` order. Empty when every part is filled.
pub fn shortfalls(want: FormatPlan, made: FormatPlan) -> Vec<FormatShort> {
    section_order()
        .into_iter()
        .filter_map(|format| {
            let wanted = plan_count(&want, format);
            let have = plan_count(&made, format);
            (have < wanted).then_some(FormatShort {
                format,
                wanted,
                made: have,
            })
        })
        .collect()
}

/// The line the exam shows for a short part: how many it has, and what the notes lack.
pub fn short_note(s: &FormatShort) -> String {
    let (part, lacks) = match s.format {
        ExamItemFormat::OpenQuestion => (
            "Part A (conceptual recall)",
            "definitions (a line \"Term: meaning\" or \"X ist ...\")",
        ),
        ExamItemFormat::CaseScenario => ("Part B (case scenarios)", "paragraphs of text"),
        ExamItemFormat::Calculation => (
            "Part C (calculations)",
            "formulas (a line with \"=\" and a digit)",
        ),
        ExamItemFormat::FillInGaps => (
            "Part D (fill in the gaps)",
            "definitions or sentences with key terms to mask",
        ),
        ExamItemFormat::SingleSelect => (
            "Part E (single select)",
            "distinct definitions or statements (at least 2)",
        ),
        ExamItemFormat::MultipleSelect => (
            "Part F (multiple select)",
            "distinct definitions or statements (at least 2)",
        ),
    };
    format!(
        "{part} has {} of the {} questions the plan asks for: the notes have too few {lacks}. Add them to the notes to fill it.",
        s.made, s.wanted
    )
}
