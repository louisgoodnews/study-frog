//! The counts card of the end-of-run screen: rated, skipped and time, with a bar for each rating.

use super::*;

/// The counts card: rated, skipped and total time, the median answer time, and a bar for each rating.
pub(super) fn counts(run: &RunView, ui: &mut egui::Ui) {
    let s = summarize(&run.events, &run.latencies);
    let rated: usize = s.rated.iter().sum();
    if rated + s.skipped == 0 {
        ui.label("There was nothing to rehearse.");
        return;
    }
    let p = palette_of(ui);
    let colors = [p.danger, p.warning, p.success, p.accent];
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            kit::stat(ui, &rated.to_string(), "rated");
            ui.add_space(18.0);
            kit::stat(ui, &s.skipped.to_string(), "skipped");
            ui.add_space(18.0);
            kit::stat(
                ui,
                &format!("{:.0} s", f64::from(s.total_ms) / 1000.0),
                "in total",
            );
            if let Some(ms) = s.median_latency_ms {
                ui.add_space(18.0);
                kit::stat(
                    ui,
                    &format!("{:.1} s", f64::from(ms) / 1000.0),
                    "median time to answer",
                );
            }
        });
        ui.add_space(6.0);
        let rows: Vec<kit::BarRow> = ["Again", "Hard", "Good", "Easy"]
            .into_iter()
            .enumerate()
            .map(|(i, name)| kit::BarRow {
                label: format!("{name}: {}", s.rated[i]),
                fraction: if rated == 0 {
                    0.0
                } else {
                    s.rated[i] as f32 / rated as f32
                },
                text: String::new(),
                color: Some(colors[i]),
            })
            .collect();
        kit::bar_rows(ui, "summary-ratings", &rows);
    });
}
