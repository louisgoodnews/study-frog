//! Mock exam templates and assembly across all six formats, and the rubric rules behind the BUG fixes.
#![allow(clippy::unwrap_used)]

use studyfrog_rehearsal::curriculum::{Chunk, chunk_markdown};
use studyfrog_rehearsal::curriculum_build::{
    ExamItemFormat, FormatPlan, assemble, plan, templates,
};
use studyfrog_rehearsal::exam_format::set_plan_count;

fn notes() -> Vec<Chunk> {
    chunk_markdown(
        "# Reliabilität\nReliabilität: consistency of measurement over repeated testing occasions.\nValidität: the degree to which a test measures what it claims to measure.\n\nThe reliability coefficient compares true score variance with observed score variance.\n\ns_e = s_x * sqrt(1 - r_xx)\n",
    )
}

#[test]
fn templates_and_assembly_support_all_six_formats() {
    let mut want = FormatPlan::default();
    for fmt in studyfrog_rehearsal::exam_format::ALL_EXAM_FORMATS {
        set_plan_count(&mut want, fmt, 1);
    }
    let qs = templates(&notes(), want);
    assert_eq!(qs.len(), 6, "{qs:?}");
    let (exam, keys) = assemble("Klausur", &qs);
    assert_eq!(exam.sections.len(), 6);
    assert_eq!(keys.len(), 6);
    assert!(studyfrog_rehearsal::mock_exam::validate_mock_exam(&exam).is_ok());
}

/// BUG-0038: a recall rubric point is the meaning from the notes, so the keyword check can test it.
#[test]
fn a_recall_rubric_point_is_the_meaning_from_the_notes() {
    let chunks = chunk_markdown("# Gueltigkeit\nGueltigkeit: misst, was er soll.\n");
    let qs = templates(&chunks, plan(3));
    let recall = qs
        .iter()
        .find(|q| q.format == ExamItemFormat::OpenQuestion)
        .unwrap();
    assert_eq!(recall.rubric, ["misst, was er soll"]);
    assert_eq!(recall.sample_answer, "Gueltigkeit: misst, was er soll.");
}

/// BUG-0038 and BUG-0053: a calculation's rubric names the quantity and expression without leaking the formula.
#[test]
fn a_calculation_is_asked_for_by_its_quantity_and_checked_by_its_expression() {
    let chunks = chunk_markdown("# Formel\nStandardfehler = s / Wurzel(n) = 2 / 2 = 1\n");
    let qs = templates(&chunks, plan(10));
    let calc = qs
        .iter()
        .find(|q| q.format == ExamItemFormat::Calculation)
        .unwrap();
    assert_eq!(calc.rubric, ["Standardfehler", "s / Wurzel(n)"]);
    assert_eq!(
        calc.prompt,
        "Give the formula for Standardfehler and explain its symbols."
    );
    assert!(!calc.prompt.contains("Wurzel"));
}

/// BUG-0052: a case template's rubric is a sentence of the notes, never the question.
#[test]
fn a_case_rubric_point_is_a_sentence_of_the_notes() {
    let chunks = chunk_markdown("# Mittelwert\nSumme durch Anzahl\n");
    let qs = templates(&chunks, plan(10));
    let case = qs
        .iter()
        .find(|q| q.format == ExamItemFormat::CaseScenario)
        .unwrap();
    assert_eq!(case.rubric, ["Summe durch Anzahl"]);
}
