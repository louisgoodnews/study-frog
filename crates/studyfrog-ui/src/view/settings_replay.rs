//! Settings: whether familiarity improves the predictions of recall on the user's own history. Advice only.

use eframe::egui;
use studyfrog_report::replay::{MIN_REVIEWS, ReplayReport, Verdict};

use crate::model::ui_language::{LangState, label, label_args};
use crate::state::State;

/// Returns the plain explanation of the familiarity replay verdict, with the fitted values when they help.
fn verdict_text(lang: &LangState, r: &ReplayReport) -> String {
    let strength = r.used.strength.to_string();
    let s_half = r.used.s_half.to_string();
    let fitted = label_args(
        lang,
        "ui-settings-replay-fitted",
        &[("strength", &strength), ("s_half", &s_half)],
    );
    match r.verdict {
        Verdict::TooFewReviews => {
            let scored = r.scored.to_string();
            let min = MIN_REVIEWS.to_string();
            label_args(
                lang,
                "ui-settings-replay-too-few",
                &[("scored", &scored), ("min", &min)],
            )
        }
        Verdict::FactorHelps => label_args(
            lang,
            "ui-settings-replay-factor-helps",
            &[("fitted", &fitted)],
        ),
        Verdict::PlainBetter => label_args(
            lang,
            "ui-settings-replay-plain-better",
            &[("fitted", &fitted)],
        ),
        Verdict::Similar => label(lang, "ui-settings-replay-similar").into_owned(),
    }
}

/// The section.
pub fn draw(state: &State, ui: &mut egui::Ui) {
    crate::view::kit::section(ui, &label(&state.lang, "ui-settings-replay-title"));
    crate::view::kit::measured(ui, |ui| body(state, ui));
}

/// The sentences of the section, at the reading measure.
fn body(state: &State, ui: &mut egui::Ui) {
    let lang = &state.lang;
    let Some(b) = &state.reports else {
        crate::view::home_hero::prose(ui, label(lang, "ui-settings-replay-loading"));
        return;
    };
    let r = &b.replay;
    ui.label(verdict_text(lang, r));
    if r.scored == 0 {
        return;
    }
    let scored = r.scored.to_string();
    let histories = r.histories.to_string();
    crate::view::home_hero::prose(
        ui,
        label_args(
            lang,
            "ui-settings-replay-counts",
            &[("scored", &scored), ("histories", &histories)],
        ),
    );
    let plain = format!("{:.3}", r.loss.0);
    let with_fam = format!("{:.3}", r.loss.1);
    crate::view::home_hero::prose(
        ui,
        label_args(
            lang,
            "ui-settings-replay-logloss",
            &[("plain", &plain), ("with_fam", &with_fam)],
        ),
    );
    let pct = format!("{:.0}", r.workload_percent.abs());
    let key = if r.workload_percent >= 0.0 {
        "ui-settings-replay-workload-more"
    } else {
        "ui-settings-replay-workload-less"
    };
    crate::view::home_hero::prose(ui, label_args(lang, key, &[("percent", &pct)]));
}
