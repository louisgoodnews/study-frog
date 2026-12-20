//! The run setup as three steps: choose what to rehearse, configure how, review and begin. The
//! step bar lets anyone jump to any step; the Next and Back buttons are the guided route.
use eframe::egui::{self, RichText};

use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::setup::SetupStep;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit_card::spanning_frame;
use crate::view::{gradient_panel, kit, setup_how, setup_review, setup_what};

mod nav;
mod start;

use nav::{go, navigation};

/// The setup's gradient header: the screen name, the step and its hint.
const SETUP_HEADER_HEIGHT: f32 = 110.0;

/// Each step with its tab label, as a catalogue key.
const STEPS: [(SetupStep, &str); 3] = [
    (SetupStep::What, "setup-step-what-tab"),
    (SetupStep::How, "setup-step-how-tab"),
    (SetupStep::Review, "setup-step-review-tab"),
];

/// The whole screen: the steps scroll, the Back and Next buttons stay in view.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if let Some(m) = &state.rehearse.mock {
        scrolled(ui, |ui| super::mock_exam_view::draw(ui, m, out));
        return;
    }
    if let Some(math) = &state.rehearse.math {
        scrolled(ui, |ui| super::math_view::draw(ui, math, out));
        return;
    }
    if let Some(cs) = &state.rehearse.case_study {
        scrolled(ui, |ui| super::case_view::draw(ui, cs, out));
        return;
    }
    if let Some(memory) = &state.rehearse.memory {
        // Not scrolled: the board sizes its cards to the height left under the HUD and message.
        kit::column(ui, kit::READING_WIDTH, |ui| {
            if state.rehearse.run.is_some() {
                ui.weak(label(&state.lang, "setup-run-open-note"));
            }
            super::memory::board::draw(ui, memory, out);
        });
        return;
    }
    if super::games::draw_active(state, ui, out) {
        return;
    }
    let step = state.rehearse.step;
    let rtl = crate::view::mirror::on(state);
    egui::Panel::bottom("setup-nav")
        .show_separator_line(false)
        .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 8)))
        .show(ui, |ui| {
            let mut mirrored = crate::view::mirror::child(ui, rtl);
            let ui = mirrored.as_mut().unwrap_or(ui);
            spanning_frame(ui, egui::Frame::new(), |ui| navigation(state, ui, out));
        });
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            spanning_frame(ui, egui::Frame::new(), |ui| {
                header(state, step, ui);
                ui.add_space(8.0);
                step_bar(state, step, ui, out);
                ui.add_space(12.0);
                match step {
                    SetupStep::What => {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(label(&state.lang, "setup-memory-timing-label"))
                                    .color(palette_of(ui).text_weak),
                            );
                            super::setup_what::timing_choice(state, ui, out);
                        });
                        ui.add_space(8.0);
                        setup_what::draw(state, ui, out);
                    }
                    SetupStep::How => setup_how::draw(state, ui, out),
                    SetupStep::Review => setup_review::draw(state, ui, out),
                }
                ui.add_space(16.0);
            });
        });
}

/// The gradient panel that names the step on screen and its hint.
fn header(state: &State, step: SetupStep, ui: &mut egui::Ui) {
    let (title, hint) = match step {
        SetupStep::What => ("setup-what-title", "setup-what-hint"),
        SetupStep::How => ("setup-how-title", "setup-how-hint"),
        SetupStep::Review => ("setup-review-title", "setup-review-hint"),
    };
    gradient_panel::panel(ui, SETUP_HEADER_HEIGHT, |ui, s| {
        ui.label(
            RichText::new(label(&state.lang, "setup-header-kicker"))
                .small()
                .color(s.gradient_text),
        );
        ui.label(
            RichText::new(label(&state.lang, title))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
        ui.label(RichText::new(label(&state.lang, hint)).color(s.gradient_text));
    });
}

/// A view of the rehearse screen in the reading column, scrolled.
fn scrolled(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui)) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| kit::column(ui, kit::READING_WIDTH, body));
}

/// The tabs of the three steps, and the step count at their end.
fn step_bar(state: &State, current: SetupStep, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        for (step, key) in STEPS {
            if ui
                .selectable_label(step == current, label(&state.lang, key))
                .clicked()
            {
                go(out, step);
            }
        }
        let n = STEPS
            .iter()
            .position(|s| s.0 == current)
            .map_or(1, |i| i + 1);
        let count = n.to_string();
        let text = label_args(&state.lang, "setup-step-count", &[("step", &count)]);
        ui.label(RichText::new(text).color(palette_of(ui).text_weak));
    });
}
