//! The tab strip of the reports screen.

use eframe::egui::{self, RichText};

use super::tab_name;
use crate::explorer_ui::{ExplorerMsg, ReportTab};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::theme::style::style_of;
use crate::view::reports::i18n::text;

/// The tabs of the reports screen, each with its label and hint keys.
const TAB_ITEMS: &[crate::view::rail::Item<ReportTab>] = &[
    (
        ReportTab::Performance,
        "reports-tab-performance",
        "reports-tab-performance-hint",
    ),
    (
        ReportTab::Memory,
        "reports-tab-memory",
        "reports-tab-memory-hint",
    ),
    (
        ReportTab::Familiarity,
        "reports-tab-familiarity",
        "reports-tab-familiarity-hint",
    ),
    (
        ReportTab::Calibration,
        "reports-tab-calibration",
        "reports-tab-calibration-hint",
    ),
    (
        ReportTab::Cognitive,
        "reports-tab-cognitive",
        "reports-tab-cognitive-hint",
    ),
    (ReportTab::Runs, "reports-tab-runs", "reports-tab-runs-hint"),
    (
        ReportTab::Habits,
        "reports-tab-habits",
        "reports-tab-habits-hint",
    ),
    (
        ReportTab::Leeches,
        "reports-tab-leeches",
        "reports-tab-leeches-hint",
    ),
    (
        ReportTab::Workload,
        "reports-tab-workload",
        "reports-tab-workload-hint",
    ),
    (ReportTab::Bio, "reports-tab-bio", "reports-tab-bio-hint"),
];

/// The tab strip. A click selects the tab; the report itself is drawn by `reports::draw`.
pub fn tabs(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let s = style_of(&p);
    let lang = &state.lang;
    let current = state.explorer.tab;
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        for &(value, label_key, tip_key) in TAB_ITEMS {
            let selected = value == current;
            let color = if selected { p.accent } else { p.text };
            let fill = if selected { s.rail_active } else { s.rail };
            let button =
                egui::Button::new(RichText::new(text(lang, label_key)).color(color)).fill(fill);
            if ui.add(button).on_hover_text(text(lang, tip_key)).clicked() {
                clicked = Some(value);
            }
        }
    });
    if let Some(tab) = clicked {
        studyfrog_logging::info!("report tab selected: {}", tab_name(tab));
        out.push(Msg::Explorer(ExplorerMsg::Tab(tab)));
    }
}
