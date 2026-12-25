//! The case-study view (STORY-0181): the vignette in a framed block, the decision with its options, the
//! justification, and the evaluation: a status pill, the choice, and a met or missing pill per rubric
//! point with its advice.

mod report;

use eframe::egui::{self, Frame, Stroke, TextEdit};
use report::report_view;

use crate::msg::Msg;
use crate::setup::case::{CaseMsg, CaseUi};
use crate::theme::palette_of;
use crate::view::games::{ui_text, ui_text_args};
use crate::view::kit;

/// Draw the case-study view for the open case.
pub fn draw(ui: &mut egui::Ui, cs: &CaseUi, out: &mut Vec<Msg>) {
    if cs.loading {
        ui.label(ui_text("games-case-loading"));
    }
    if let Some(error) = &cs.error {
        let pal = palette_of(ui);
        ui.colored_label(pal.danger, error);
    }
    let Some((_, case)) = cs.cases.get(cs.current) else {
        close(ui, out);
        return;
    };
    let cur = (cs.current + 1).to_string();
    let tot = cs.cases.len().to_string();
    ui.label(ui_text_args(
        "games-case-progress",
        &[("current", &cur), ("total", &tot)],
    ));
    vignette(ui, &case.vignette);
    ui.add_space(12.0);
    ui.label(egui::RichText::new(&case.decision_prompt).strong());
    for (i, option) in case.options.iter().enumerate() {
        let mut on = cs.picked.get(i).copied().unwrap_or(false);
        if ui.checkbox(&mut on, option).changed() {
            out.push(Msg::Case(CaseMsg::Pick(i, on)));
        }
    }
    ui.add_space(12.0);
    let justification = ui_text("games-your-justification");
    ui.label(&justification);
    let mut text = cs.rationale.clone();
    let field = ui.add(
        TextEdit::multiline(&mut text)
            .desired_rows(6)
            .desired_width(f32::INFINITY)
            .hint_text(ui_text("games-case-justification-hint")),
    );
    field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &justification));
    if field.changed() {
        out.push(Msg::Case(CaseMsg::Rationale(text)));
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if kit::primary_button(ui, &ui_text("games-case-check"))
            .on_hover_text(ui_text("games-case-check-hint"))
            .clicked()
        {
            out.push(Msg::Case(CaseMsg::Submit));
        }
        if cs.cases.len() > 1
            && kit::quiet_button(ui, &ui_text("games-case-next"))
                .on_hover_text(ui_text("games-case-next-hint"))
                .clicked()
        {
            out.push(Msg::Case(CaseMsg::Next));
        }
        close(ui, out);
    });
    if cs.pending {
        ui.add_space(8.0);
        ui.label(ui_text("games-case-checking"));
    }
    if let Some(note) = &cs.note {
        let pal = palette_of(ui);
        ui.colored_label(pal.warning, note);
    }
    if let Some(report) = &cs.report {
        ui.add_space(12.0);
        report_view(ui, report, &case.rubric_criteria, cs.checked_by_model);
    }
}

/// Draws the button that closes the case studies and returns to the setup.
fn close(ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if kit::quiet_button(ui, &ui_text("games-case-close"))
        .on_hover_text(ui_text("games-case-close-hint"))
        .clicked()
    {
        out.push(Msg::Case(CaseMsg::Close));
    }
}

/// Draws a case vignette as text inside a bordered panel.
fn vignette(ui: &mut egui::Ui, text: &str) {
    let pal = palette_of(ui);
    Frame::new()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(10)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_max_width(ui.available_width());
            ui.label(text);
        });
}
