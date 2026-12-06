//! Offline question plans: the questions of each format the notes can supply, and how many there are.

use crate::curriculum::Chunk;
use crate::curriculum_build::GeneratedQuestion;
use crate::curriculum_choices::{multiple_select_pool, single_select_pool};
use crate::curriculum_gaps::make_gap_question;
use crate::exam_format::{ExamItemFormat, FormatPlan, plan_count, set_plan_count};

use super::build::{calculation, key_point, paragraphs};
use super::terms::{meaning_of, term_of};

/// Offline questions from the notes' definitions, formulas, text, and synthesized gaps/choices.
pub fn templates(chunks: &[Chunk], wanted: FormatPlan) -> Vec<GeneratedQuestion> {
    let p = pool(chunks);
    let mut out = Vec::new();
    out.extend(
        p.open
            .into_iter()
            .take(plan_count(&wanted, ExamItemFormat::OpenQuestion)),
    );
    out.extend(
        p.gaps
            .into_iter()
            .take(plan_count(&wanted, ExamItemFormat::FillInGaps)),
    );
    out.extend(
        p.single
            .into_iter()
            .take(plan_count(&wanted, ExamItemFormat::SingleSelect)),
    );
    out.extend(
        p.multiple
            .into_iter()
            .take(plan_count(&wanted, ExamItemFormat::MultipleSelect)),
    );
    out.extend(
        p.calc
            .into_iter()
            .take(plan_count(&wanted, ExamItemFormat::Calculation)),
    );
    out.extend(
        p.case
            .into_iter()
            .take(plan_count(&wanted, ExamItemFormat::CaseScenario)),
    );
    out
}

/// How many questions of each format the notes can supply offline (BUG-0055).
pub fn material(chunks: &[Chunk]) -> FormatPlan {
    let p = pool(chunks);
    let mut plan = FormatPlan::default();
    set_plan_count(&mut plan, ExamItemFormat::OpenQuestion, p.open.len());
    set_plan_count(&mut plan, ExamItemFormat::FillInGaps, p.gaps.len());
    set_plan_count(&mut plan, ExamItemFormat::SingleSelect, p.single.len());
    set_plan_count(&mut plan, ExamItemFormat::MultipleSelect, p.multiple.len());
    set_plan_count(&mut plan, ExamItemFormat::Calculation, p.calc.len());
    set_plan_count(&mut plan, ExamItemFormat::CaseScenario, p.case.len());
    plan
}

/// The offline question pools, one list per format.
struct Pool {
    open: Vec<GeneratedQuestion>,
    gaps: Vec<GeneratedQuestion>,
    single: Vec<GeneratedQuestion>,
    multiple: Vec<GeneratedQuestion>,
    calc: Vec<GeneratedQuestion>,
    case: Vec<GeneratedQuestion>,
}

/// Collect the offline questions of every format from the notes.
fn pool(chunks: &[Chunk]) -> Pool {
    let mut open = Vec::new();
    let mut calc = Vec::new();
    let mut case = Vec::new();
    let mut gaps = Vec::new();
    for c in chunks {
        for d in &c.definitions {
            open.push(GeneratedQuestion {
                format: ExamItemFormat::OpenQuestion,
                prompt: format!("Explain the following in your own words: {}", term_of(d)),
                sample_answer: d.clone(),
                rubric: vec![meaning_of(d)],
                points: 2,
                topic: c.topic.clone(),
                options: Vec::new(),
                correct_indices: Vec::new(),
                gap_hints: Vec::new(),
                gap_answers: Vec::new(),
            });
            if let Some(gq) = make_gap_question(&c.topic, d) {
                gaps.push(gq);
            }
        }
        calc.extend(c.formulas.iter().map(|f| calculation(f, &c.topic)));
        for para in paragraphs(&c.text) {
            let n = case.len() + 1;
            case.push(GeneratedQuestion {
                format: ExamItemFormat::CaseScenario,
                prompt: format!(
                    "Case {n}: a colleague applies the ideas of {} in a new study. Which points must the study respect?",
                    c.topic
                ),
                sample_answer: para.chars().take(240).collect(),
                rubric: vec![key_point(&para, &c.topic)],
                points: 4,
                topic: c.topic.clone(),
                options: Vec::new(),
                correct_indices: Vec::new(),
                gap_hints: Vec::new(),
                gap_answers: Vec::new(),
            });
            if c.definitions.is_empty()
                && let Some(gq) = make_gap_question(&c.topic, &key_point(&para, &c.topic))
            {
                gaps.push(gq);
            }
        }
    }
    Pool {
        open,
        gaps,
        single: single_select_pool(chunks),
        multiple: multiple_select_pool(chunks),
        calc,
        case,
    }
}
