//! Settings section for reading speed baseline and testing.

use eframe::egui;

use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::reading_test::{ReadingTestMsg, TEXT, TestPhase, current_wpm};
use crate::state::State;

/// Pushes a reading test message onto the output.
fn test_msg(out: &mut Vec<Msg>, m: ReadingTestMsg) {
    out.push(Msg::ReadingTest(m));
}

/// Where the reading-speed baseline comes from, and the test that measures it.
pub fn reading_speed(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    crate::view::kit::section(ui, &label(lang, "ui-settings-reading-title"));
    let source = label(
        lang,
        if state.app.reading_wpm.is_some() {
            "ui-settings-reading-source-measured"
        } else {
            "ui-settings-reading-source-default"
        },
    );
    let wpm = current_wpm(state).to_string();
    ui.label(label_args(
        lang,
        "ui-settings-reading-wpm-summary",
        &[("wpm", &wpm), ("source", &source)],
    ));
    crate::view::home_hero::prose(ui, label(lang, "ui-settings-reading-note"));
    match state.reading_test.phase {
        TestPhase::Idle => idle(state, ui, out),
        TestPhase::Reading(_) => {
            ui.group(|ui| ui.label(TEXT));
            ui.label(label(lang, "ui-settings-reading-prompt"));
            if ui
                .button(label(lang, "ui-settings-reading-finish"))
                .on_hover_text(label(lang, "ui-settings-reading-finish-hint"))
                .clicked()
            {
                test_msg(out, ReadingTestMsg::Finish);
            }
        }
        TestPhase::Result(Some(wpm)) => {
            let wpm_s = wpm.to_string();
            ui.label(label_args(
                lang,
                "ui-settings-reading-result",
                &[("wpm", &wpm_s)],
            ));
            ui.horizontal(|ui| {
                if ui
                    .button(label(lang, "ui-settings-reading-use"))
                    .on_hover_text(label(lang, "ui-settings-reading-use-hint"))
                    .clicked()
                {
                    test_msg(out, ReadingTestMsg::Save);
                }
                if ui
                    .button(label(lang, "ui-settings-reading-discard"))
                    .on_hover_text(label(lang, "ui-settings-reading-discard-hint"))
                    .clicked()
                {
                    test_msg(out, ReadingTestMsg::Discard);
                }
            });
        }
        TestPhase::Result(None) => {
            ui.label(label(lang, "ui-settings-reading-invalid"));
            if ui
                .button(label(lang, "ui-settings-reading-retry"))
                .on_hover_text(label(lang, "ui-settings-reading-retry-hint"))
                .clicked()
            {
                test_msg(out, ReadingTestMsg::Start);
            }
        }
    }
}

/// Draws the reading speed controls when no test runs: a button to measure the speed and, when one is set, a button to use the default speed.
fn idle(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.horizontal(|ui| {
        if ui
            .button(label(lang, "ui-settings-reading-measure"))
            .on_hover_text(label(lang, "ui-settings-reading-measure-hint"))
            .clicked()
        {
            test_msg(out, ReadingTestMsg::Start);
        }
        if state.app.reading_wpm.is_some()
            && ui
                .button(label(lang, "ui-settings-reading-reset"))
                .on_hover_text(label(lang, "ui-settings-reading-reset-hint"))
                .clicked()
        {
            test_msg(out, ReadingTestMsg::Reset);
        }
    });
}
