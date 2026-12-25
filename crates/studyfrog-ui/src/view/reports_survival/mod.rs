//! True retention, young and mature retention, and the forgetting curve of each stability tier, measured
//! next to what FSRS predicts (STORY-0107). Every number is written out.

use std::cell::RefCell;

use eframe::egui;
use studyfrog_report::retention_survival::SurvivalReport;

use crate::model::ui_language::LangState;
use crate::view::kit;
use crate::view::reports::i18n::{lang_id, text};

mod summary;
mod tiers;

use summary::{CachedSummary, build_summary, summary_key};
use tiers::tier;

/// Formats an optional ratio as a whole percentage, or says there are no reviews.
pub(super) fn percent(x: Option<f32>, lang: &LangState) -> String {
    x.map_or_else(
        || text(lang, "reports-survival-no-reviews").into_owned(),
        |v| format!("{:.0} %", v * 100.0),
    )
}

/// The section, under the retention by gap.
pub fn draw(s: &SurvivalReport, lang: &LangState, ui: &mut egui::Ui) {
    kit::section(ui, &text(lang, "reports-survival-heading"));
    kit::reading(ui, |ui| ui.weak(text(lang, "reports-survival-desc")));
    thread_local! {
        static CACHE: RefCell<Option<CachedSummary>> = const { RefCell::new(None) };
    }
    let id = lang_id(lang);
    let (counts, half_lives) = summary_key(s);
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        CACHE.with(|cell| {
            let mut slot = cell.borrow_mut();
            let hit = slot
                .as_ref()
                .is_some_and(|c| c.cat == id && c.counts == counts && c.half_lives == half_lives);
            if !hit {
                *slot = None;
            }
            let c = slot.get_or_insert_with(|| build_summary(id, s, lang));
            for line in &c.kpis {
                ui.label(line);
            }
            match &c.halflife {
                Some(line) => ui.label(line),
                None => ui.weak(text(lang, "reports-survival-halflife-none")),
            };
        });
    });
    kit::section(ui, &text(lang, "reports-survival-curves-heading"));
    kit::reading(ui, |ui| ui.weak(text(lang, "reports-survival-curves-desc")));
    let mut any = false;
    for (i, t) in s
        .tiers
        .iter()
        .enumerate()
        .filter(|(_, t)| t.total.reviews > 0)
    {
        tier(t, i, lang, ui);
        any = true;
    }
    if !any {
        ui.label(text(lang, "reports-survival-curves-empty"));
    }
}
