//! Step 2 of the run setup: preset, mode, order, size and what happens to the schedule. The rarer
//! filters sit under "More options".
mod format;
mod limits;
mod more;

use eframe::egui;
use studyfrog_core::plan::{Order, StateFilter};
use studyfrog_core::run::RunMode;

use crate::model::ui_language::label;
use crate::msg::{Msg, MsgRehearsal};
use crate::setup::{Preset, SetupEdit};
use crate::state::State;

/// The presets, each with its label key.
const PRESETS: [(Preset, &str); 5] = [
    (Preset::Spaced, "setup-preset-spaced"),
    (Preset::EverythingInOrder, "setup-preset-in-order"),
    (Preset::Shuffled, "setup-preset-shuffled"),
    (Preset::Hardest, "setup-preset-hardest"),
    (Preset::Stalest, "setup-preset-stalest"),
];

/// The orders, each with its label key.
const ORDERS: [(Order, &str); 7] = [
    (Order::Due, "setup-order-due"),
    (Order::Sequential, "setup-order-sequential"),
    (Order::HardestFirst, "setup-order-hardest"),
    (Order::EasiestFirst, "setup-order-easiest"),
    (Order::StalestFirst, "setup-order-stalest"),
    (
        Order::LowestRetrievability,
        "setup-order-lowest-retrievability",
    ),
    (Order::LeastFamiliar, "setup-order-least-familiar"),
];

/// The states of the items, each with its label key.
const STATES: [(StateFilter, &str); 5] = [
    (StateFilter::Any, "setup-state-any"),
    (StateFilter::New, "setup-state-new"),
    (StateFilter::Learned, "setup-state-learned"),
    (StateFilter::Due, "setup-state-due"),
    (StateFilter::NotDue, "setup-state-not-due"),
];

/// The shares of the items in a typed run, each with its label key.
const SAMPLING: [(u8, &str); 4] = [
    (100, "setup-sampling-all"),
    (75, "setup-sampling-random-75"),
    (50, "setup-sampling-random-50"),
    (25, "setup-sampling-random-25"),
];

/// What an exam is, as the setup states it.
const EXAM_RULES: &str = "setup-exam-rules";

/// Pushes a setup edit onto the output as a rehearsal message.
fn edit(out: &mut Vec<Msg>, e: SetupEdit) {
    out.push(Msg::Rehearsal(MsgRehearsal::Setup(e)));
}

/// The step.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let form = &state.rehearse.form;
    let active_preset = crate::setup::preset_of(form);
    ui.horizontal_wrapped(|ui| {
        for (preset, key) in PRESETS {
            if ui
                .selectable_label(active_preset == Some(preset), label(&state.lang, key))
                .on_hover_text(label(&state.lang, "setup-preset-hint"))
                .clicked()
            {
                edit(out, SetupEdit::Preset(preset));
            }
        }
    });
    ui.add_space(6.0);
    crate::view::setup_pacing::draw(state, ui, out);
    ui.add_space(6.0);
    format::draw(state, ui, out);
    crate::view::games::draw_setup_buttons(ui, out);
    if form.mode == RunMode::Exam {
        ui.weak(label(&state.lang, EXAM_RULES));
    }
    if form.mode == RunMode::Answer {
        typed_sampling(state, ui, out);
    }
    ui.label(label(&state.lang, "setup-order-label"));
    ui.horizontal_wrapped(|ui| {
        for (order, key) in ORDERS {
            if ui
                .selectable_label(form.order == order, label(&state.lang, key))
                .clicked()
            {
                edit(out, SetupEdit::Order(order));
            }
        }
    });
    let mut shuffle = form.shuffle;
    if ui
        .checkbox(&mut shuffle, label(&state.lang, "setup-shuffle-checkbox"))
        .changed()
    {
        edit(out, SetupEdit::Shuffle(shuffle));
    }
    limits::limit_controls(state, ui, out);
    limits::schedule(state, ui, out);
    ui.collapsing(label(&state.lang, "setup-more-options"), |ui| {
        more::more(state, ui, out)
    });
}

/// The share of the items that a typed run samples, and the note on what the rest does.
fn typed_sampling(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let form = &state.rehearse.form;
    ui.horizontal(|ui| {
        ui.label(label(&state.lang, "setup-sampling-label"));
        for (pct, key) in SAMPLING {
            let chosen = form.typed_sample.unwrap_or(100) == pct;
            if ui
                .selectable_label(chosen, label(&state.lang, key))
                .clicked()
            {
                let val = if pct == 100 { None } else { Some(pct) };
                edit(out, SetupEdit::TypedSample(val));
            }
        }
    });
    ui.weak(label(&state.lang, "setup-sampling-note"));
}
