//! The Within a run section of the Habits tab: where recall starts to fall, and the pace by time and by position.

use super::*;
use crate::model::ui_language::LangState;
use crate::view::reports::i18n::{text, text_args};

/// The rows of one pace table, one for each bucket that has reviews.
fn pace_rows(buckets: &[PaceBucket], unit: &str, lang: &LangState) -> Vec<DetailRow> {
    buckets
        .iter()
        .filter(|b| b.reviews > 0)
        .map(|b| {
            let r = pace_rate(b).unwrap_or(0.0);
            let reviews = b.reviews.to_string();
            let median = seconds(b.median_ms);
            DetailRow {
                label: range(b, unit),
                fraction: r,
                value: percent(r),
                detail: text_args(
                    lang,
                    "reports-habits-pace-detail",
                    &[("reviews", &reviews), ("median", &median)],
                ),
            }
        })
        .collect()
}

/// The Within a run section: where accuracy starts to fall, and the recall and pace by time and by position.
pub(super) fn fatigue(f: &FatigueReport, lang: &LangState, ui: &mut egui::Ui) {
    kit::section(ui, &text(lang, "reports-habits-fatigue-heading"));
    ui.weak(text(lang, "reports-habits-fatigue-desc"));
    match &f.inflection {
        Some(i) => {
            let minutes = i.minutes.to_string();
            let rise = format!("{:.0}", i.latency_rise.max(0.0) * 100.0);
            let drop = format!("{:.0}", i.recall_drop_points.max(0.0));
            let line = match i.items {
                Some(n) => {
                    let items = n.to_string();
                    text_args(
                        lang,
                        "reports-habits-inflection-items",
                        &[
                            ("minutes", &minutes),
                            ("items", &items),
                            ("rise", &rise),
                            ("drop", &drop),
                        ],
                    )
                }
                None => text_args(
                    lang,
                    "reports-habits-inflection",
                    &[("minutes", &minutes), ("rise", &rise), ("drop", &drop)],
                ),
            };
            ui.label(line);
        }
        None if f.sessions > 0 => {
            let sessions = f.sessions.to_string();
            ui.label(text_args(
                lang,
                "reports-habits-steady",
                &[("sessions", &sessions)],
            ));
        }
        None => {
            ui.label(text(lang, "reports-habits-no-runs"));
        }
    }
    let pace = pace_text(&f.baseline);
    ui.label(text_args(
        lang,
        "reports-habits-first-ten",
        &[("pace", &pace)],
    ));
    detail_rows(
        ui,
        "reports-fatigue-time",
        &pace_rows(&f.by_time, "min", lang),
    );
    ui.add_space(8.0);
    detail_rows(
        ui,
        "reports-fatigue-position",
        &pace_rows(&f.by_position, "items", lang),
    );
}
