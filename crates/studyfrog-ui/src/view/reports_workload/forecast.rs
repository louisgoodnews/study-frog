//! The Workload ahead section: the horizon and the reviews or minutes choices, the summary and the detail rows.

use super::*;

/// The horizons offered.
pub const HORIZONS: [u16; 3] = [30, 90, 365];

/// Days shown for a stored choice.
pub fn horizon_of(stored: u16) -> usize {
    usize::from(if stored == 0 { 30 } else { stored })
}

/// The horizon and the reviews or study minutes choices shown above the forecast.
fn choices(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let days = horizon_of(state.explorer.horizon);
    ui.horizontal_wrapped(|ui| {
        ui.label("Show:");
        for h in HORIZONS {
            if ui
                .selectable_label(days == usize::from(h), format!("{h} days"))
                .clicked()
            {
                out.push(Msg::Explorer(ExplorerMsg::Horizon(h)));
            }
        }
        ui.separator();
        for (on, name) in [(false, "Reviews"), (true, "Study minutes")] {
            if ui
                .selectable_label(state.explorer.minutes == on, name)
                .clicked()
            {
                out.push(Msg::Explorer(ExplorerMsg::Minutes(on)));
            }
        }
    });
}

/// The Workload ahead section: the simulated load for the chosen horizon, as a summary and detail rows.
pub(super) fn forecast(plan: &Plan, state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    kit::section(ui, "Workload ahead");
    ui.weak(format!(
        "Each card's FSRS or SM-2 state carried forward in 16 simulated futures, with your ratings, {:.0} % of days missed and {:.1} new card(s) a day.",
        plan.miss_probability * 100.0,
        plan.new_per_day
    ));
    choices(state, ui, out);
    let days = horizon_of(state.explorer.horizon).min(plan.forecast.len());
    let f = &plan.forecast[..days];
    ui.label(format!(
        "About {:.0} reviews and {:.0} minutes of study in the next {days} days.",
        sum(f, load_total),
        sum(f, |x| x.minutes)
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
