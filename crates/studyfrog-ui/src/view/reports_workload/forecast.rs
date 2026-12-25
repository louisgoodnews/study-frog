//! The Workload ahead section: the horizon and the reviews or minutes choices, the summary and the detail rows.

use super::*;
use crate::view::reports::i18n::{text, text_args};

/// The horizons offered.
pub const HORIZONS: [u16; 3] = [30, 90, 365];

/// Days shown for a stored choice.
pub fn horizon_of(stored: u16) -> usize {
    usize::from(if stored == 0 { 30 } else { stored })
}

/// The horizon and the reviews or study minutes choices shown above the forecast.
fn choices(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let days = horizon_of(state.explorer.horizon);
    ui.horizontal_wrapped(|ui| {
        ui.label(text(lang, "reports-workload-show"));
        for h in HORIZONS {
            let h_str = h.to_string();
            let lbl = text_args(lang, "reports-workload-days", &[("days", &h_str)]);
            if ui.selectable_label(days == usize::from(h), lbl).clicked() {
                out.push(Msg::Explorer(ExplorerMsg::Horizon(h)));
            }
        }
        ui.separator();
        for (on, key) in [
            (false, "reports-workload-reviews"),
            (true, "reports-workload-minutes"),
        ] {
            if ui
                .selectable_label(state.explorer.minutes == on, text(lang, key))
                .clicked()
            {
                out.push(Msg::Explorer(ExplorerMsg::Minutes(on)));
            }
        }
    });
}

/// The Workload ahead section: the simulated load for the chosen horizon, as a summary and detail rows.
pub(super) fn forecast(plan: &Plan, state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    kit::section(ui, &text(lang, "reports-workload-heading"));
    let miss = format!("{:.0}", plan.miss_probability * 100.0);
    let new_d = format!("{:.1}", plan.new_per_day);
    ui.weak(text_args(
        lang,
        "reports-workload-desc",
        &[("miss", &miss), ("new", &new_d)],
    ));
    choices(state, ui, out);
    let days = horizon_of(state.explorer.horizon).min(plan.forecast.len());
    let f = &plan.forecast[..days];
    let reviews = format!("{:.0}", sum(f, load_total));
    let minutes_total = format!("{:.0}", sum(f, |x| x.minutes));
    let days_s = days.to_string();
    ui.label(text_args(
        lang,
        "reports-workload-summary",
        &[
            ("reviews", &reviews),
            ("minutes", &minutes_total),
            ("days", &days_s),
        ],
    ));
    let minutes = state.explorer.minutes;
    let spans = rows_of(days);
    let value = |a: usize, b: usize| {
        if minutes {
            sum(&f[a..b], |x| x.minutes)
        } else {
            sum(&f[a..b], load_total)
        }
    };
    let most = spans
        .iter()
        .map(|(a, b)| value(*a, *b))
        .fold(0.0_f32, f32::max);
    let rows: Vec<DetailRow> = spans
        .iter()
        .map(|(a, b)| row(f, *a, *b, minutes, most))
        .collect();
    detail_rows(ui, "reports-workload", &rows);
}
