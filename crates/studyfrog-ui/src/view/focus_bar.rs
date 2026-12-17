//! The focus timer in the top bar (STORY-0112): a quiet "Focus" button while idle, the phase and time left
//! while it runs; its menu starts, pauses, resets, skips the break and picks the preset and the stack. A card
//! offers the break and a diary entry when a work block ends.
mod rest;
pub use rest::*;

use eframe::egui::{self, RichText};

use crate::focus_timer::{self as ft, PRESETS, Phase, Preset};
use crate::focus_ui::{FocusMsg, msg};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

/// Returns the focus timer label: Focus, Paused or Break, with the time remaining.
fn label(state: &State) -> String {
    let f = &state.recall.focus;
    if ft::is_idle(f) {
        return "Focus".to_owned();
    }
    let word = match (f.phase, ft::is_running(f)) {
        (Phase::Work, true) => "Focus",
        (Phase::Work, false) => "Paused",
        (_, _) => "Break",
    };
    format!("{word} {}", ft::clock(ft::remaining(f, state.now)))
}

/// The pill's hover text: what the timer is for.
fn tip(state: &State) -> String {
    let f = &state.recall.focus;
    match f.stack.as_deref().and_then(|s| stack_title(state, s)) {
        Some(t) => format!("Focus timer · {t}"),
        None => "Focus timer".to_owned(),
    }
}

/// Returns the title of the stack with the given folder, or nothing when there is no vault or stack.
fn stack_title<'a>(state: &'a State, folder: &str) -> Option<&'a str> {
    let v = state.vault.as_ref()?;
    v.overview
        .stacks
        .iter()
        .find(|s| s.folder == folder)
        .map(|s| s.title.as_str())
}

/// The button in the top bar and its menu.
pub fn pill(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let f = &state.recall.focus;
    if ft::is_running(f) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(500));
    }
    let r = if ft::is_idle(f) {
        crate::view::icons::icon_button(ui, crate::view::icons::Glyph::Timer, "Focus timer", false)
    } else {
        let label = label(state);
        let font = crate::typo::font(ui, crate::typo::Tier::Label);
        let widest =
            crate::typo::text_width(ui.ctx(), &crate::typo::figure_template(&label), &font);
        let pad = 2.0 * ui.spacing().button_padding.x;
        let text = RichText::new(label).color(palette_of(ui).accent);
        ui.add(egui::Button::new(text).min_size(egui::vec2(widest + pad, 0.0))) // hover: from the caller
    };
    egui::Popup::menu(&r)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| menu(state, ui, out));
    r.on_hover_text(tip(state));
}

/// Draws the focus timer controls: start, pause or resume, skip the break and reset the timer.
fn controls(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let f = &state.recall.focus;
    ui.horizontal(|ui| {
        let (go, word) = if ft::is_running(f) {
            (FocusMsg::Pause, "Pause the timer")
        } else if ft::is_idle(f) {
            (FocusMsg::Start, "Start focusing")
        } else {
            (FocusMsg::Start, "Resume the timer")
        };
        if kit::primary_button(ui, word)
            .on_hover_text("Starts or resumes the focus timer.")
            .clicked()
        {
            out.push(msg(go));
        }
        if f.phase != Phase::Work
            && ui
                .button("Skip the break")
                .on_hover_text("Skips the break and goes on with the run.")
                .clicked()
        {
            out.push(msg(FocusMsg::SkipBreak));
        }
        if !ft::is_idle(f)
            && ui
                .button("Reset the timer")
                .on_hover_text("Sets the timer back to zero.")
                .clicked()
        {
            out.push(msg(FocusMsg::Reset));
        }
    });
}
