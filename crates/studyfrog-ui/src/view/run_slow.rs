//! A quiet line during a run when the answer just revealed took far longer than the run's usual, and the setting
//! that turns it off (STORY-0103). It never blocks or interrupts.

use eframe::egui;
use studyfrog_core::event::LatencyKind;
use studyfrog_rehearsal::session::{ItemPhase, current_item};
use studyfrog_report::fatigue::latency_spike;

use crate::app_settings_ui::SettingsTabMsg;
use crate::msg::Msg;
use crate::run_state::RunView;
use crate::state::State;
use crate::view::help::{tr_lang, tr_lang_args};

/// How many times slower than the run's usual the answer on screen was, when it is a spike.
pub fn slow_factor(run: &RunView) -> Option<f32> {
    if run.session.phase != ItemPhase::Revealed {
        return None;
    }
    let item = current_item(&run.session)?;
    let reveals: Vec<_> = run
        .latencies
        .iter()
        .filter(|l| matches!(l.kind, LatencyKind::Flip | LatencyKind::Answer))
        .collect();
    let (last, earlier) = reveals.split_last()?;
    if last.item != item {
        return None;
    }
    let earlier: Vec<u32> = earlier.iter().map(|l| l.ms).collect();
    latency_spike(&earlier, last.ms)
}

/// The line under the card, when it applies and is not switched off.
pub fn notice(state: &State, run: &RunView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if state.app.slow_answer_notice_off {
        return;
    }
    let Some(factor) = slow_factor(run) else {
        return;
    };
    let lang = &state.lang;
    let factor = format!("{factor:.1}");
    ui.horizontal_wrapped(|ui| {
        ui.weak(tr_lang_args(
            lang,
            "ui-misc-slow-notice",
            &[("factor", &factor)],
        ));
        if ui
            .small_button(tr_lang(lang, "ui-misc-slow-hide"))
            .on_hover_text(tr_lang(lang, "ui-misc-slow-hide-hint"))
            .clicked()
        {
            out.push(Msg::SettingsTab(SettingsTabMsg::SlowAnswerNotice(false)));
        }
    });
}

/// The setting on the Rehearsal tab of the settings.
pub fn setting(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    crate::view::kit::section(ui, &tr_lang(lang, "ui-misc-slow-setting-title"));
    let mut on = !state.app.slow_answer_notice_off;
    if ui
        .checkbox(&mut on, tr_lang(lang, "ui-misc-slow-setting-toggle"))
        .changed()
    {
        out.push(Msg::SettingsTab(SettingsTabMsg::SlowAnswerNotice(on)));
    }
    crate::view::home_hero::prose(ui, tr_lang(lang, "ui-misc-slow-setting-desc"));
}
