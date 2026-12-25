//! The history of runs: mode, pacing, planned and used time and answers a minute, with a filter by mode.

use eframe::egui;
use studyfrog_core::civil::format_date;
use studyfrog_core::run::RunMode;
use studyfrog_service::run_history::{RunSummary, format_label};

use crate::explorer_ui::ExplorerMsg;
use crate::model::ui_language::LangState;
use crate::msg::Msg;
use crate::run_time::run_line;
use crate::state::State;
use crate::view::reports::i18n::{text, text_args};

/// An exam's result, or why it has none.
pub(crate) fn exam_text(r: &RunSummary, lang: &LangState) -> Option<String> {
    if r.mode != RunMode::Exam {
        return None;
    }
    Some(match &r.exam {
        Some(e) => {
            let percent = format!("{:.1}", e.percent);
            let grade = studyfrog_core::exam::grade_badge(e.grade);
            let passed = text(
                lang,
                if e.passed {
                    "reports-runs-passed"
                } else {
                    "reports-runs-not-passed"
                },
            );
            let (answered, items) = (e.answered.to_string(), e.items.to_string());
            text_args(
                lang,
                "reports-runs-exam",
                &[
                    ("percent", &percent),
                    ("grade", &grade),
                    ("passed", &passed),
                    ("answered", &answered),
                    ("items", &items),
                ],
            )
        }
        None => text(lang, "reports-runs-not-graded").into_owned(),
    })
}

/// Describes one past run as a line: its date, mode, rated and skipped counts or the exam result, how it ended, and its pacing.
fn line(r: &RunSummary, lang: &LangState) -> String {
    let date = format_date(studyfrog_core::civil::date_from_days(
        r.started_ms.div_euclid(86_400_000),
    ));
    let how = text(
        lang,
        if r.state == "finished" {
            "reports-runs-finished"
        } else {
            "reports-runs-stopped"
        },
    );
    let counts = exam_text(r, lang).unwrap_or_else(|| {
        let (rated, skipped) = (r.rated.to_string(), r.skipped.to_string());
        text_args(
            lang,
            "reports-runs-counts",
            &[("rated", &rated), ("skipped", &skipped)],
        )
    });
    let mode = format_label(r.mode, r.cloze);
    let pacing = run_line(r.pacing, r.used_ms, r.rated);
    text_args(
        lang,
        "reports-runs-line",
        &[
            ("date", &date),
            ("mode", mode),
            ("counts", &counts),
            ("how", &how),
            ("pacing", &pacing),
        ],
    )
}

/// The tab.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let Some(b) = &state.reports else {
        ui.label(text(lang, "reports-computing"));
        return;
    };
    let mode = state.explorer.mode;
    ui.horizontal(|ui| {
        ui.label(text(lang, "reports-runs-show"));
        for (m, key) in [
            (None, "reports-runs-mode-all"),
            (Some(RunMode::Flip), "reports-runs-mode-flip"),
            (Some(RunMode::Answer), "reports-runs-mode-answer"),
            (Some(RunMode::Exam), "reports-runs-mode-exam"),
            (Some(RunMode::Match), "reports-runs-mode-match"),
        ] {
            if ui.selectable_label(mode == m, text(lang, key)).clicked() {
                out.push(Msg::Explorer(ExplorerMsg::Mode(m)));
            }
        }
    });
    let shown: Vec<&RunSummary> = b
        .runs
        .iter()
        .filter(|r| mode.is_none_or(|m| r.mode == m))
        .collect();
    if shown.is_empty() {
        ui.weak(text(lang, "reports-runs-empty"));
        return;
    }
    egui::ScrollArea::vertical().show(ui, |ui| {
        crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
            crate::view::home_hero::card(ui, |ui| {
                ui.set_width(ui.available_width());
                for r in shown {
                    ui.label(line(r, lang));
                }
            });
        });
    });
}
