use super::*;
use crate::view::games::{ui_text, ui_text_args};

/// Formula shown above the working rows.
const SE_FORMULA: &str = "s_e = s_x * sqrt(1 - r_xx)";
/// Symbol of the standard error of measurement.
const SE_SYMBOL: &str = "s_e";

/// Keys of the keypad, in rows.
pub(in super::super) const KEYS: [[&str; 4]; 4] = [
    ["7", "8", "9", "Del"],
    ["4", "5", "6", "C"],
    ["1", "2", "3", "-"],
    ["0", ".", "", ""],
];

/// Draw the drill.
pub fn draw(ui: &mut egui::Ui, d: &MathDrill, out: &mut Vec<Msg>) {
    let pal = palette_of(ui);
    let e = &d.exercise;
    let sx = e.s_x.to_string();
    let rxx = e.r_xx.to_string();
    ui.label(ui_text_args(
        "games-math-problem",
        &[("sx", &sx), ("rxx", &rxx)],
    ));
    ui.horizontal_wrapped(|ui| {
        kit::pill(ui, &format!("s_x = {}", e.s_x), pal.accent);
        kit::pill(ui, &format!("r_xx = {}", e.r_xx), pal.accent);
    });
    ui.label(egui::RichText::new(SE_FORMULA).strong());
    ui.add_space(10.0);
    ui.label(ui_text("games-math-working-label"));
    let trace = se_trace(e.s_x, e.r_xx);
    let wrong = d.feedback.as_ref().and_then(|f| f.diagnosis.deviates_at);
    for i in 0..3 {
        row(
            ui,
            d,
            i,
            &trace,
            (wrong == Some(i), d.solution || i < d.hints),
            out,
        );
    }
    ui.add_space(6.0);
    answer_row(ui, d, out);
    keypad(ui, d, out);
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if kit::primary_button(ui, &ui_text("games-math-check"))
            .on_hover_text(ui_text("games-math-check-hint"))
            .clicked()
        {
            out.push(Msg::Math(MathMsg::Check));
        }
        if d.hints < STEP_LABELS.len()
            && kit::quiet_button(ui, &ui_text("hint-toggle"))
                .on_hover_text(ui_text("games-math-hint-hint"))
                .clicked()
        {
            out.push(Msg::Math(MathMsg::Hint));
        }
        if kit::quiet_button(ui, &ui_text("games-math-show-solution"))
            .on_hover_text(ui_text("games-math-show-solution-hint"))
            .clicked()
        {
            out.push(Msg::Math(MathMsg::Solution));
        }
        if kit::quiet_button(ui, &ui_text("games-math-new"))
            .on_hover_text(ui_text("games-math-new-hint"))
            .clicked()
        {
            out.push(Msg::Math(MathMsg::Next));
        }
        if kit::quiet_button(ui, &ui_text("games-math-close"))
            .on_hover_text(ui_text("games-math-close-hint"))
            .clicked()
        {
            out.push(Msg::Math(MathMsg::Close));
        }
    });
    feedback(ui, d, &pal);
    if d.solution {
        solution(ui, d, &trace);
    }
}

/// Draws one working row of the maths drill: its step label, its editable value, and a highlight when it deviates from the trace.
pub(in super::super) fn row(
    ui: &mut egui::Ui,
    d: &MathDrill,
    i: usize,
    trace: &[TraceStep],
    (deviates, revealed): (bool, bool),
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    let edge = if deviates { pal.danger } else { pal.border };
    Frame::new()
        .stroke(Stroke::new(if deviates { 2.0 } else { 1.0 }, edge))
        .corner_radius(8)
        .inner_margin(8)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(STEP_LABELS[i]);
                let mut text = d.steps[i].clone();
                let field = ui.add(TextEdit::singleline(&mut text).desired_width(140.0));
                let aria = ui_text_args("games-math-working-aria", &[("step", STEP_LABELS[i])]);
                field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &aria));
                if field.gained_focus() || field.clicked() {
                    out.push(Msg::Math(MathMsg::Active(i)));
                }
                if field.changed() {
                    out.push(Msg::Math(MathMsg::Step(i, text)));
                }
                // The correct value is shown only with the solution: it would give the answer away.
                if let (true, Some(step)) = (revealed, trace.get(i)) {
                    ui.weak(format!("({})", fmt(step.value)));
                }
            });
        });
    ui.add_space(4.0);
}

/// Draws the field for the final answer and sends the change.
pub(in super::super) fn answer_row(ui: &mut egui::Ui, d: &MathDrill, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        ui.label(SE_SYMBOL);
        let mut text = d.answer.clone();
        let field = ui.add(
            TextEdit::singleline(&mut text)
                .hint_text(ui_text("games-math-answer-hint"))
                .desired_width(140.0),
        );
        let aria = ui_text("games-math-answer-aria");
        field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &aria));
        if field.changed() {
            out.push(Msg::Math(MathMsg::Answer(text)));
        }
    });
}
