use super::*;
use crate::view::help::{tr, tr_args};

/// Radio buttons for single choice, checkboxes for multiple select, then the Submit button (its label and
/// hover text given by the caller).
pub(in super::super) fn answering(
    block: &ChoiceBlock,
    picked: &[bool],
    (label, tip): (&str, &str),
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let multiple = is_multiple(block);
    // The boxes and circles take a visible outline in the weak text colour, so they show on both themes.
    let p = crate::theme::palette_of(ui);
    ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(1.5, p.text_weak);
    ui.visuals_mut().widgets.hovered.bg_stroke = egui::Stroke::new(1.5, p.accent);
    let hint = tr("ui-misc-choice-pick-hint");
    for (i, option) in block.options.iter().enumerate() {
        let response = if multiple {
            let mut on = picked[i];
            let response = ui.checkbox(&mut on, option.text.as_str());
            if response.changed() {
                out.push(Msg::Rehearsal(MsgRehearsal::Choice(ChoiceMsg::Pick(i))));
            }
            response
        } else {
            let response = ui.radio(picked[i], option.text.as_str());
            if response.clicked() {
                out.push(Msg::Rehearsal(MsgRehearsal::Choice(ChoiceMsg::Pick(i))));
            }
            response
        };
        response.on_hover_text(&hint);
    }
    ui.add_space(6.0);
    let clicked = ui
        .add_enabled_ui(can_submit(picked), |ui| {
            kit::primary_button(ui, label).on_hover_text(tip)
        })
        .inner
        .clicked();
    if clicked {
        out.push(Msg::Rehearsal(MsgRehearsal::Choice(ChoiceMsg::Submit)));
    }
    ui.add_space(4.0);
}

/// The options after the answer, drawn as the mock exam's result is: correct options in the success
/// colour on a tinted fill, wrong picks in the danger colour, the rest plain. The marks and the notes
/// are in words too, so the result does not rest on colour alone.
pub(in super::super) fn answered(block: &ChoiceBlock, picked: &[bool], ui: &mut egui::Ui) {
    let p = palette_of(ui);
    for (i, option) in block.options.iter().enumerate() {
        let (fill, stroke, color, label) = match (option.correct, picked[i]) {
            (true, true) => (
                tint(p.success, 40),
                Stroke::new(2.0, p.success),
                p.success,
                tr_args(
                    "ui-misc-choice-correct-picked",
                    &[("mark", "+ "), ("text", &option.text)],
                ),
            ),
            (true, false) => (
                tint(p.success, 40),
                Stroke::new(2.0, p.success),
                p.success,
                tr_args(
                    "ui-misc-choice-correct",
                    &[("mark", "+ "), ("text", &option.text)],
                ),
            ),
            (false, true) => (
                tint(p.danger, 40),
                Stroke::new(2.0, p.danger),
                p.danger,
                tr_args(
                    "ui-misc-choice-wrong-picked",
                    &[("mark", "x "), ("text", &option.text)],
                ),
            ),
            (false, false) => (
                p.surface,
                Stroke::new(1.0, p.border),
                p.text_weak,
                format!("  {}", option.text),
            ),
        };
        // A framed row, not a button: the result is read, not clicked.
        egui::Frame::new()
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new(label).color(color).strong());
            });
        ui.add_space(4.0);
    }
}
