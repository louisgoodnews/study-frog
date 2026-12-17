use super::*;

/// A memory game with three cards turned, so the screenshot shows a face-up card, a matched pair
/// and a mismatch waiting to hide. The clock is parked far in the future, so nothing hides by itself.
pub fn memory_demo(model: &mut Model) {
    use studyfrog_rehearsal::memory::{flip_tile, new_memory_session};
    let cards: Vec<(String, String)> = (0..6)
        .map(|i| (format!("Front {i}"), format!("Back {i}")))
        .collect();
    let mut s = new_memory_session(&cards, 6, 7, 900, None);
    let of_pair = |s: &studyfrog_rehearsal::memory::MemorySession, p: u32| -> Vec<usize> {
        s.tiles
            .iter()
            .enumerate()
            .filter(|(_, t)| t.pair == p)
            .map(|(i, _)| i)
            .collect()
    };
    let (a, b, c) = (of_pair(&s, 0), of_pair(&s, 1), of_pair(&s, 2));
    for i in [a[0], a[1], b[0], c[0]] {
        if let Ok(next) = flip_tile(&s, i) {
            s = next;
        }
    }
    model.state.screen = Screen::Rehearse;
    model.state.rehearse.memory = Some(crate::setup::memory::MemoryUi {
        session: Some(s),
        started_ms: i64::MAX / 2,
        ..Default::default()
    });
}

/// A finished memory game with its victory dialog open, as the screenshot of the summary.
pub fn memory_won(model: &mut Model) {
    use studyfrog_rehearsal::memory::{flip_tile, new_memory_session};
    use studyfrog_rehearsal::memory_summary::{MemoryTimer, victory_summary};
    let cards: Vec<(String, String)> = (0..4)
        .map(|i| (format!("Front {i}"), format!("Back {i}")))
        .collect();
    let mut s = new_memory_session(&cards, 4, 7, 900, None);
    s.elapsed_ms = 74_000;
    for p in 0..4u32 {
        let idx: Vec<usize> = s
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, t)| t.pair == p)
            .map(|(i, _)| i)
            .collect();
        for i in idx {
            if let Ok(next) = flip_tile(&s, i) {
                s = next;
            }
        }
    }
    let prior = Some(95_000);
    model.state.screen = Screen::Rehearse;
    let summary = victory_summary(&s, MemoryTimer::Stopwatch, prior);
    model.state.rehearse.memory = Some(crate::setup::memory::MemoryUi {
        session: Some(s),
        started_ms: i64::MAX / 2,
        prior_best_ms: prior,
        ..Default::default()
    });
    model.state.modal =
        summary.map(|v| crate::modal_types::Modal::MemorySummary(Box::new(v), prior));
}

/// The memory game's demo screens, by name (`memory-demo`, `memory-won`).
pub fn memory_setup(model: &mut Model, name: &str) -> Option<Vec<crate::effect::Effect>> {
    match name {
        "memory-demo" => memory_demo(model),
        "memory-won" => memory_won(model),
        "case-demo" => case_demo(model),
        "math-demo" => math_demo(model),
        "mock-demo" => mock::mock_demo(model),
        "mock-graded" => mock::mock_graded(model),
        _ => return None,
    }
    Some(Vec::new())
}

/// A case study open with a choice ticked and a justification checked, so the evaluation shows.
pub fn case_demo(model: &mut Model) {
    use studyfrog_rehearsal::case_study::CaseStudyItem;
    let case = CaseStudyItem {
        vignette: "A clinic wants a short screen for anxiety. Staff are rushed, the test must be quick to score, and the clinic serves patients from several language groups.".to_owned(),
        decision_prompt: "Which instrument should the clinic use?".to_owned(),
        options: vec!["Short screen".to_owned(), "Full interview".to_owned(), "Self-report scale".to_owned()],
        expected_choices: vec!["Short screen".to_owned()],
        rubric_criteria: vec!["addresses scoring speed".to_owned(), "cites criterion validity".to_owned(), "addresses language groups".to_owned()],
    };
    let rationale = "A short screen keeps the scoring speed the staff need, and its criterion validity is documented.".to_owned();
    let mut cs = crate::setup::case::CaseUi {
        cases: vec![(studyfrog_core::uid::Uid(1), case.clone())],
        picked: vec![true, false, false],
        rationale: rationale.clone(),
        ..Default::default()
    };
    cs.report = Some(studyfrog_agent::rubric_eval::fallback_evaluate(
        &rationale,
        true,
        &case.rubric_criteria,
    ));
    model.state.screen = Screen::Rehearse;
    model.state.rehearse.case_study = Some(cs);
}

/// A math drill with the first row right and the second one missing its square root, checked.
pub fn math_demo(model: &mut Model) {
    use studyfrog_rehearsal::formula_trace::se_trace;
    let drill = crate::setup::math::new_drill(11);
    let trace = se_trace(drill.exercise.s_x, drill.exercise.r_xx);
    let mut drill = drill;
    drill.steps[0] = format!("{}", trace[0].value);
    drill.steps[1] = format!("{}", trace[0].value);
    let drill = crate::setup::math::MathDrill {
        feedback: Some(crate::setup::math::Feedback {
            diagnosis: studyfrog_rehearsal::formula_trace::diagnose_se(
                drill.exercise.s_x,
                drill.exercise.r_xx,
                &[trace[0].value, trace[0].value],
            ),
            answer_correct: false,
        }),
        ..drill
    };
    model.state.screen = Screen::Rehearse;
    model.state.rehearse.math = Some(drill);
}
