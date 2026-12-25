use super::*;
use crate::view::games::{ui_text, ui_text_args};

/// Draws the keypad that types into the active working row.
pub(in super::super) fn keypad(ui: &mut egui::Ui, d: &MathDrill, out: &mut Vec<Msg>) {
    ui.add_space(6.0);
    ui.label(ui_text_args(
        "games-math-keypad-into",
        &[("step", STEP_LABELS[d.active])],
    ));
    let tip = ui_text("games-math-keypad-hint");
    for r in KEYS {
        ui.horizontal(|ui| {
            for k in r.into_iter().filter(|k| !k.is_empty()) {
                if kit::quiet_button(ui, k).on_hover_text(&tip).clicked() {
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
    let (color, key) = match verdict(f.answer_correct, rows_right) {
        Verdict::WellWorked => (pal.success, "games-math-verdict-ok"),
        Verdict::AnswerRightRowWrong => (pal.warning, "games-math-verdict-row"),
        Verdict::AnswerOutside => (pal.warning, "games-math-verdict-outside"),
    };
    let row = f
        .diagnosis
        .deviates_at
        .and_then(|i| STEP_LABELS.get(i))
        .map(|label| ui_text_args("games-math-check-row", &[("label", label)]));
    Frame::new()
        .stroke(Stroke::new(2.0, color))
        .corner_radius(10)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.colored_label(color, ui_text(key));
            if let Some(row) = row {
                ui.label(row);
            }
            ui.label(&f.diagnosis.message);
        });
}

/// Draws the full worked solution: the value of each step and the score.
pub(in super::super) fn solution(ui: &mut egui::Ui, d: &MathDrill, trace: &[TraceStep]) {
    ui.add_space(8.0);
    ui.label(egui::RichText::new(ui_text("games-math-full-solution")).strong());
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
    let raw = e.raw.to_string();
    let mean = e.mean.to_string();
    let sx = e.s_x.to_string();
    ui.label(ui_text_args(
        "games-math-person-score",
        &[("raw", &raw), ("mean", &mean), ("sx", &sx)],
    ));
    let z = format!("{:.2}", r.z);
    let t = format!("{:.1}", r.t_score);
    let iq = format!("{:.1}", r.iq_score);
    ui.label(ui_text_args(
        "games-math-z-t-iq",
        &[("z", &z), ("t", &t), ("iq", &iq)],
    ));
    let low = format!("{:.1}", r.band.0);
    let high = format!("{:.1}", r.band.1);
    ui.label(ui_text_args(
        "games-math-ci-band",
        &[("low", &low), ("high", &high)],
    ));
}

/// Formats a value to three decimal places.
pub(in super::super) fn fmt(x: f64) -> String {
    format!("{x:.3}")
}
