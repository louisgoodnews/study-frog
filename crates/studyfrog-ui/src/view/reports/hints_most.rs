//! The items that most often needed a hint in the reports (STORY-0326).

use eframe::egui;
use studyfrog_service::reports::HintReport;

use crate::model::ui_language::{LangState, label, label_args};
use crate::view::kit;

/// The items that most often needed a hint, with their familiarity when they have a history.
pub(crate) fn most(h: &HintReport, lang: &LangState, ui: &mut egui::Ui) {
    if h.most_hinted.is_empty() {
        return;
    }
    kit::reading(ui, |ui| {
        ui.label(label(lang, "reports-hints-most").into_owned())
    });
    for it in &h.most_hinted {
        let (hinted, reviews) = (it.hinted.to_string(), it.reviews.to_string());
        let (key, shown) = match it.percent {
            Some(p) => ("reports-hints-item", format!("{p} %")),
            None => ("reports-hints-item-new", String::new()),
        };
        let text = label_args(
            lang,
            key,
            &[
                ("title", it.title.as_str()),
                ("hinted", hinted.as_str()),
                ("reviews", reviews.as_str()),
                ("percent", shown.as_str()),
            ],
        );
        kit::reading(ui, |ui| ui.label(text));
    }
}
