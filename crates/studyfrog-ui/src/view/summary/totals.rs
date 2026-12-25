//! The counts card of the end-of-run screen: rated, skipped and time, with a bar for each rating.

use super::*;
use crate::model::ui_language::LangState;
use crate::view::reports::i18n::{text, text_args};

/// The counts card: rated, skipped and total time, the median answer time, and a bar for each rating.
pub(super) fn counts(run: &RunView, lang: &LangState, ui: &mut egui::Ui) {
    let s = summarize(&run.events, &run.latencies);
    let rated: usize = s.rated.iter().sum();
    if rated + s.skipped == 0 {
        ui.label(text(lang, "summary-empty"));
        return;
    }
    let p = palette_of(ui);
    let colors = [p.danger, p.warning, p.success, p.accent];
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            kit::stat(ui, &rated.to_string(), &text(lang, "summary-stat-rated"));
            ui.add_space(18.0);
            kit::stat(
                ui,
                &s.skipped.to_string(),
                &text(lang, "summary-stat-skipped"),
            );
            ui.add_space(18.0);
            let total_s = format!("{:.0}", f64::from(s.total_ms) / 1000.0);
            kit::stat(
                ui,
                &text_args(lang, "reports-unit-sec", &[("value", &total_s)]),
                &text(lang, "summary-stat-total"),
            );
            if let Some(ms) = s.median_latency_ms {
                ui.add_space(18.0);
                let med_s = format!("{:.1}", f64::from(ms) / 1000.0);
                kit::stat(
                    ui,
                    &text_args(lang, "reports-unit-sec", &[("value", &med_s)]),
                    &text(lang, "summary-stat-median"),
                );
            }
        });
        ui.add_space(6.0);
        let keys = ["rating-again", "rating-hard", "rating-good", "rating-easy"];
        let rows: Vec<kit::BarRow> = keys
            .into_iter()
            .enumerate()
            .map(|(i, key)| {
                let name = text(lang, key);
                let count = s.rated[i].to_string();
                kit::BarRow {
                    label: text_args(
                        lang,
                        "reports-exp-rating-bar",
                        &[("name", name.as_ref()), ("count", &count)],
                    ),
                    fraction: if rated == 0 {
                        0.0
                    } else {
                        s.rated[i] as f32 / rated as f32
                    },
                    text: String::new(),
                    color: Some(colors[i]),
                }
            })
            .collect();
        kit::bar_rows(ui, "summary-ratings", &rows);
    });
}
