use eframe::egui::{self, Color32};
use studyfrog_agent::rubric_eval::EvalReport;

use crate::theme::palette_of;
use crate::view::kit;

/// The status of an answer and its colour, from the choice and the overall score.
fn verdict(report: &EvalReport, pal: &crate::theme::Palette) -> (&'static str, Color32) {
    if report.choice_valid && report.overall_pct >= 80.0 {
        ("Solid decision", pal.success)
    } else if report.overall_pct >= 50.0 {
        ("Partial match", pal.warning)
    } else if !report.choice_valid {
        ("Alternative procedure recommended", pal.danger)
    } else {
        ("Needs more justification", pal.danger)
    }
}

/// The evaluation of a case answer: the status, the choice, the source and a met or missing pill per rubric point.
pub(super) fn report_view(
    ui: &mut egui::Ui,
    report: &EvalReport,
    rubric: &[String],
    by_model: bool,
) {
    let pal = palette_of(ui);
    let (status, color) = verdict(report, &pal);
    ui.horizontal_wrapped(|ui| {
        kit::pill(ui, status, color);
        kit::pill(ui, &format!("{:.0} %", report.overall_pct), pal.accent);
        if report.choice_valid {
            kit::pill(ui, "Choice: the expected one", pal.success);
        } else {
            kit::pill(ui, "Choice: not the expected one", pal.danger);
        }
    });
    let source = if by_model {
        "Checked by the local model."
    } else {
        "Checked by word overlap, without a model."
    };
    ui.label(egui::RichText::new(source).color(pal.text_weak));
    for (criterion, result) in rubric.iter().zip(&report.criteria) {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if result.met {
                kit::pill(ui, "Met", pal.success);
            } else {
                kit::pill(ui, "Missing", pal.danger);
            }
            ui.label(criterion);
        });
        if !result.feedback.is_empty() {
            ui.label(egui::RichText::new(&result.feedback).color(pal.text_weak));
        }
    }
    if let Some(caveats) = report.caveats.as_deref().filter(|c| !c.trim().is_empty()) {
        ui.add_space(8.0);
        ui.label(egui::RichText::new(caveats).color(pal.text_weak));
    }
}
