//! The overview of the calibration report: the count of entries, the metric cards and the
//! assessment of the bias between rating and accuracy.
use eframe::egui;
use studyfrog_report::calibration::{CalibrationReport, bias_explanation, bias_label};

use crate::model::ui_language::LangState;
use crate::view::reports::i18n::{text, text_args};

/// One metric as a card: a caption above its large value.
fn metric_card(ui: &mut egui::Ui, title: &str, value: String) {
    crate::view::home_hero::card(ui, |ui| {
        ui.vertical(|ui| {
            ui.weak(title);
            ui.label(
                egui::RichText::new(value)
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong(),
            );
        });
    });
}

/// The overview section: the basis count, the metric cards, and the assessment with its gap.
pub(super) fn overview(cal: &CalibrationReport, lang: &LangState, ui: &mut egui::Ui) {
    crate::view::kit::section(ui, &text(lang, "reports-cal-heading"));

    let entries = cal.entries_used.to_string();
    let reviews = cal.reviews_evaluated.to_string();
    ui.label(text_args(
        lang,
        "reports-cal-basis",
        &[("entries", &entries), ("reviews", &reviews)],
    ));

    if cal.entries_used == 0 {
        ui.add_space(4.0);
        crate::view::kit::reading(ui, |ui| ui.weak(text(lang, "reports-cal-empty")));
        return;
    }

    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        if let Some(s) = cal.mean_self_score {
            metric_card(
                ui,
                &text(lang, "reports-cal-self-rated"),
                format!("{:.0} %", s * 100.0),
            );
        }
        if let Some(a) = cal.mean_accuracy {
            metric_card(
                ui,
                &text(lang, "reports-cal-accuracy"),
                format!("{:.0} %", a * 100.0),
            );
        }
        if let Some(f) = cal.mean_familiarity {
            metric_card(
                ui,
                &text(lang, "reports-cal-familiarity"),
                format!("{:.0} %", f * 100.0),
            );
        }
        if let Some(score) = cal.score {
            metric_card(
                ui,
                &text(lang, "reports-cal-score"),
                format!("{:.0} %", score * 100.0),
            );
        }
    });

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.strong(text(lang, "reports-cal-assessment"));
        ui.label(bias_label(cal.bias));
        if let Some(d) = cal.delta {
            let gap = format!("{:+0.1}", d * 100.0);
            ui.weak(text_args(lang, "reports-cal-gap-paren", &[("gap", &gap)]));
        }
    });
    crate::view::kit::reading(ui, |ui| ui.weak(bias_explanation(cal.bias)));
}
