//! The first-run setup wizard on screen (STORY-0212, TASK-0299): the stepper, the body of the current step and the
//! buttons. It replaces the central panel while it is open. The steps' bodies are in `wizard/steps.rs`.

pub mod installed;
mod nav;
pub mod pull;
pub mod pull_view;
pub mod speech;
pub mod speech_view;
pub mod steps;
pub mod types;
pub mod update;

use eframe::egui::{self, RichText};
use studyfrog_config::wizard::{self as flow, Installed, Status, Wizard};

use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::style::Style;
use crate::view::wizard::installed::installed_of;
use crate::view::wizard::types::{WizardMsg, flow_of, title_key};
use crate::view::{gradient_panel, home_hero, kit};

/// The height of the headline panel, in points (EPIC-073, STORY-0242).
const HEADLINE_HEIGHT: f32 = 150.0;

/// The wizard's whole screen: the headline on the gradient, the stepper and the step in cards, the buttons.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let current = flow_of(&state.wizard);
    let installed = installed_of(state);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            kit::column(ui, 860.0, |ui| {
                ui.add_space(16.0);
                gradient_panel::panel(ui, HEADLINE_HEIGHT, |ui, s| headline(state, ui, s));
                ui.add_space(12.0);
                home_hero::card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    stepper(state, &current, &installed, ui, out);
                });
                ui.add_space(12.0);
                home_hero::card(ui, |ui| {
                    steps::body(state, &current, &installed, ui, out);
                });
                ui.add_space(12.0);
                if flow::current(&current) == flow::Step::Minilm {
                    home_hero::card(ui, |ui| speech_view::section(state, ui, out));
                    ui.add_space(12.0);
                }
                nav::nav(state, &current, ui, out);
            });
        });
}

/// The title and the note that every step is optional, on the gradient.
fn headline(state: &State, ui: &mut egui::Ui, s: Style) {
    ui.label(
        RichText::new(label(&state.lang, "wizard-headline-title"))
            .size(crate::typo::size(ui, crate::typo::Tier::Heading))
            .strong()
            .color(s.gradient_text),
    );
    ui.add(
        egui::Label::new(
            RichText::new(label(&state.lang, "wizard-headline-note")).color(s.gradient_text),
        )
        .wrap(),
    );
}

/// The Settings entry that runs the setup again (STORY-0212). Nothing is downloaded by opening it.
pub fn reopen(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    kit::section(ui, &label(lang, "wizard-reopen-heading"));
    crate::view::home_hero::prose(ui, label(lang, "wizard-reopen-note"));
    if ui
        .button(label(lang, "wizard-reopen-button"))
        .on_hover_text(label(lang, "wizard-reopen-hint"))
        .clicked()
    {
        out.push(Msg::Wizard(WizardMsg::Start));
    }
}

/// One button per step, with its status as the hint. The vault is chosen before the wizard starts, so it has none.
fn stepper(
    state: &State,
    current: &Wizard,
    installed: &Installed,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    ui.horizontal_wrapped(|ui| {
        for step in flow::STEPS.into_iter().filter(|s| *s != flow::Step::Vault) {
            let status = flow::status(step, installed, current);
            let hint = match status {
                Status::Current => "wizard-stepper-current-hint",
                Status::Done => "wizard-stepper-done-hint",
                Status::Skipped => "wizard-stepper-skipped-hint",
                Status::Pending => "wizard-stepper-pending-hint",
            };
            if ui
                .selectable_label(status == Status::Current, label(lang, title_key(step)))
                .on_hover_text(label(lang, hint))
                .clicked()
            {
                out.push(Msg::Wizard(WizardMsg::Goto(step)));
            }
        }
    });
}
