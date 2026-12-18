use super::*;

/// Draws the keypad that types into the active working row.
pub(in super::super) fn keypad(ui: &mut egui::Ui, d: &MathDrill, out: &mut Vec<Msg>) {
    ui.add_space(6.0);
    ui.label(format!("Keypad types into: {}", STEP_LABELS[d.active]));
    for r in KEYS {
        ui.horizontal(|ui| {
            for k in r.into_iter().filter(|k| !k.is_empty()) {
                if kit::quiet_button(ui, k)
                    .on_hover_text("Types this key into the row the keypad shows.")
                    .clicked()
                {
                    out.push(Msg::Math(MathMsg::Key(k.to_owned())));
                }
            }
        });
    }
}

/// Draws the feedback card for an answer: whether it is correct, which row to check, and the diagnosis.
pub(in super::super) fn feedback(ui: &mut egui::Ui, d: &MathDrill, pal: &crate::theme::Palette) {
    let Some(f) = &d.feedback else {
        return;
    };
    ui.add_space(8.0);
    let rows_right = f.diagnosis.deviates_at.is_none();
    let (color, text) = match verdict(f.answer_correct, rows_right) {
        Verdict::WellWorked => (pal.success, "Correct. Well worked."),
        Verdict::AnswerRightRowWrong => (
            pal.warning,
            "The final answer is within tolerance, but a working row is wrong.",
        ),
        Verdict::AnswerOutside => (pal.warning, "Not yet: the answer is outside the tolerance."),
    };
    let row = f
        .diagnosis
        .deviates_at
        .and_then(|i| STEP_LABELS.get(i))
        .map(|label| format!("Check the row {label}."));
    Frame::new()
        .stroke(Stroke::new(2.0, color))
        .corner_radius(10)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.colored_label(color, text);
            if let Some(row) = row {
                ui.label(row);
            }
            ui.label(&f.diagnosis.message);
        });
}

/// Draws the full worked solution: the value of each step and the score.
pub(in super::super) fn solution(ui: &mut egui::Ui, d: &MathDrill, trace: &[TraceStep]) {
    ui.add_space(8.0);
    ui.label(egui::RichText::new("Full solution").strong());
    for (label, step) in STEP_LABELS.iter().zip(trace) {
        ui.label(format!("{label} = {}", fmt(step.value)));
    }
    score(ui, d, trace);
}

/// The result of the exercise: the person's standard scores and the confidence band of the true score
/// around the raw score (EPIC-062). Shown with the solution, since the band depends on the answer.
pub(in super::super) fn score(ui: &mut egui::Ui, d: &MathDrill, trace: &[TraceStep]) {
    let e = &d.exercise;
    let se = trace.last().map_or(0.0, |s| s.value);
    let r = score_report(e.raw, e.mean, e.s_x, se);
    ui.add_space(6.0);
    ui.label(format!(
        "A person scores {} on this test (mean {}, s_x {}).",
        e.raw, e.mean, e.s_x
    ));
    ui.label(format!(
        "z = {:.2}, T score = {:.1}, IQ-scale score = {:.1}.",
        r.z, r.t_score, r.iq_score
    ));
    ui.label(format!(
        "95% confidence band for the true score: {:.1} to {:.1}.",
        r.band.0, r.band.1
    ));
}

/// Formats a value to three decimal places.
pub(in super::super) fn fmt(x: f64) -> String {
    format!("{x:.3}")
}
