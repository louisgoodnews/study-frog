//! The case study's controls and check result, and whether the item on screen is a case study (STORY-0199).
use super::super::*;
use crate::msg::MsgRehearsal;
use crate::view::help::tr;

/// Whether the item on screen is a case study (its options replace the typed answer box).
pub(super) fn is_case_item(run: &RunView) -> bool {
    current_item(&run.session)
        .and_then(|uid| run.content.get(&uid))
        .is_some_and(|c| c.case.is_some())
}

/// The case study's options and justification, and the check of them (STORY-0199).
pub(crate) fn case_controls(
    run: &RunView,
    case: &studyfrog_rehearsal::case_study::CaseStudyItem,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.label(egui::RichText::new(&case.decision_prompt).strong());
    for (i, option) in case.options.iter().enumerate() {
        let mut on = run.case_run.picks.get(i).copied().unwrap_or(false);
        if ui.checkbox(&mut on, option).changed() {
            out.push(Msg::Case(crate::setup::case::CaseMsg::RunPick(i, on)));
        }
    }
    if let Some(text) = text_field(
        ui,
        &tr("ui-misc-case-justification"),
        &run.answer,
        &tr("ui-misc-case-justification-hint"),
        4,
    ) {
        out.push(Msg::Rehearsal(MsgRehearsal::AnswerEdited(text)));
    }
    let ready = !run.answer.trim().is_empty();
    let check = ui.add_enabled_ui(ready, |ui| {
        kit::primary_button(ui, &tr("ui-misc-case-check"))
            .on_hover_text(tr("ui-misc-case-check-hint"))
    });
    if check.inner.clicked() {
        out.push(Msg::Case(crate::setup::case::CaseMsg::RunCheck));
        out.push(Msg::Rehearsal(MsgRehearsal::RunAction(Action::Flip)));
    }
    ui.add_space(4.0);
}

/// The check's result under the revealed answer: the choice, and a met or missing pill per rubric point.
pub(crate) fn case_result(run: &RunView, ui: &mut egui::Ui) {
    let Some(report) = &run.case_run.report else {
        return;
    };
    let pal = palette_of(ui);
    ui.horizontal_wrapped(|ui| {
        if report.choice_valid {
            kit::pill(ui, &tr("ui-misc-case-choice-valid"), pal.success);
        } else {
            kit::pill(ui, &tr("ui-misc-case-choice-invalid"), pal.danger);
        }
    });
    for result in &report.criteria {
        ui.horizontal_wrapped(|ui| {
            if !result.checked {
                kit::pill(ui, &tr("ui-misc-case-not-checked"), pal.text_weak);
            } else if result.met {
                kit::pill(ui, &tr("ui-misc-case-met"), pal.success);
            } else {
                kit::pill(ui, &tr("ui-misc-case-missing"), pal.danger);
            }
            ui.label(&result.criterion);
        });
    }
}
