//! The buttons under a wizard step: Back, Skip, and Next or Finish. Back is off on the first step; the summary ends
//! with Finish.
use eframe::egui;
use studyfrog_config::wizard::{self as flow, Step, Wizard};

use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::state::State;
use crate::view::kit;
use crate::view::wizard::types::WizardMsg;

/// Back, skip, and next or finish.
pub(super) fn nav(state: &State, current: &Wizard, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let step = flow::current(current);
    ui.horizontal(|ui| {
        let first = step == Step::LocalModel;
        if ui
            .add_enabled(!first, egui::Button::new(label(lang, "wizard-back-button")))
            .on_hover_text(label(lang, "wizard-back-hint"))
            .on_disabled_hover_text(label(lang, "wizard-back-first-hint"))
            .clicked()
        {
            out.push(Msg::Wizard(WizardMsg::Previous));
        }
        if step != Step::Summary
            && kit::quiet_button(ui, &label(lang, "wizard-skip-button"))
                .on_hover_text(label(lang, "wizard-skip-hint"))
                .clicked()
        {
            out.push(Msg::Wizard(WizardMsg::Skip));
        }
        if step == Step::Summary {
            if kit::primary_button(ui, &label(lang, "wizard-finish-button"))
                .on_hover_text(label(lang, "wizard-finish-hint"))
                .clicked()
            {
                out.push(Msg::Wizard(WizardMsg::Finish));
            }
        } else if kit::primary_button(ui, &label(lang, "wizard-next-button"))
            .on_hover_text(label(lang, "wizard-next-hint"))
            .clicked()
        {
            out.push(Msg::Wizard(WizardMsg::Next));
        }
    });
}
