//! The tutorials: their entry in the help screen's tree and the card that guides through the steps.

use eframe::egui::{self, Align2, Order, RichText, vec2};

use crate::help_types::HelpMsg;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::tutorial::{FIRST_STEPS, TutorialMsg, current};

/// Pushes a tutorial message, wrapped as a help message, onto the output.
fn send(out: &mut Vec<Msg>, m: TutorialMsg) {
    out.push(Msg::Help(HelpMsg::Tutorial(m)));
}

/// The tutorial section of the help screen's tree.
pub fn tutorials(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.label(RichText::new(label(lang, "ui-modals-tutorial-heading")).strong());
    if state.vault.is_none() {
        ui.weak(label(lang, "ui-modals-tutorial-no-vault"));
        return;
    }
    let key = if state.help.tutorial.is_some() {
        "ui-modals-tutorial-restart"
    } else {
        "ui-modals-tutorial-start"
    };
    if ui
        .button(label(lang, key))
        .on_hover_text(label(lang, "ui-modals-tutorial-start-hint"))
        .clicked()
    {
        send(out, TutorialMsg::Start);
    }
}

/// The card of the step under way, at the lower right of every screen.
pub fn panel(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some((t, step)) = current(state) else {
        return;
    };
    let lang = &state.lang;
    egui::Area::new(egui::Id::unique("tutorial-panel"))
        .order(Order::Foreground)
        .anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, -40.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_max_width(320.0);
                let n = FIRST_STEPS.len();
                let step_s = (t.step + 1).to_string();
                let total_s = n.to_string();
                ui.weak(label_args(
                    lang,
                    "ui-modals-tutorial-step",
                    &[("step", &step_s), ("total", &total_s)],
                ));
                ui.label(RichText::new(label(lang, step.title)).strong());
                ui.label(label(lang, step.text));
                if t.done {
                    ui.label(RichText::new(label(lang, "ui-modals-tutorial-done")).strong());
                }
                buttons(t.done, t.step + 1 == n, lang, ui, out);
            });
        });
}

/// Draws the tutorial buttons: Next or Finish once the step is done, Show me where before that, and End tutorial.
fn buttons(done: bool, last: bool, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        let next_key = if last {
            "ui-modals-tutorial-finish"
        } else {
            "ui-modals-tutorial-next"
        };
        if done
            && ui
                .button(label(lang, next_key))
                .on_hover_text(label(lang, "ui-modals-tutorial-next-hint"))
                .clicked()
        {
            send(out, TutorialMsg::Next);
        }
        if !done
            && ui
                .button(label(lang, "ui-modals-tutorial-show"))
                .on_hover_text(label(lang, "ui-modals-tutorial-show-hint"))
                .clicked()
        {
            send(out, TutorialMsg::Show);
        }
        if ui
            .button(label(lang, "ui-modals-tutorial-end"))
            .on_hover_text(label(lang, "ui-modals-tutorial-end-hint"))
            .clicked()
        {
            send(out, TutorialMsg::Stop);
        }
    });
}
