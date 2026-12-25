//! The reports headline (EPIC-070, STORY-0218): the title and the CSV exports on the gradient panel, then the tabs.

use eframe::egui::{self, RichText};

use crate::explorer_ui::ReportTab;
use crate::library_ui::LibraryMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::transfer_ui::TransferMsg;
use crate::view::gradient_panel;
use crate::view::reports::i18n::text;

mod tabs;

pub use tabs::tabs;

/// The height of the headline panel, in points.
const HEADER_HEIGHT: f32 = 64.0;

/// The title and the two CSV exports, on the gradient panel.
pub fn headline(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(text(&state.lang, "reports-heading"))
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong()
                    .color(s.gradient_text),
            );
            export_buttons(state, ui, out);
        });
    });
}

/// Draws the Export as CSV buttons, which write the reports into the vault exports folder or into a folder the user picks.
fn export_buttons(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let button = egui::Button::new(text(lang, "reports-export-csv"));
    if ui
        .add_enabled(state.vault.is_some(), button)
        .on_hover_text(text(lang, "reports-export-csv-hint"))
        .clicked()
    {
        log_export("into the vault exports folder");
        out.push(Msg::Library(LibraryMsg::Transfer(
            TransferMsg::ExportReport(false),
        )));
    }
    let pick = egui::Button::new(text(lang, "reports-save-csv"));
    if ui
        .add_enabled(state.vault.is_some(), pick)
        .on_hover_text(text(lang, "reports-save-csv-hint"))
        .clicked()
    {
        log_export("to a chosen folder");
        let to = TransferMsg::ExportReport(true);
        out.push(Msg::Library(LibraryMsg::Transfer(to)));
    }
}

/// Logs a CSV export request going `to` a place. One log call keeps `export_buttons` simple.
fn log_export(to: &str) {
    studyfrog_logging::info!("CSV export requested {to}");
}

/// The name of a tab, for logs and timings.
pub fn tab_name(tab: ReportTab) -> &'static str {
    match tab {
        ReportTab::Performance => "performance",
        ReportTab::Memory => "memory",
        ReportTab::Familiarity => "familiarity",
        ReportTab::Calibration => "calibration",
        ReportTab::Cognitive => "cognitive",
        ReportTab::Runs => "runs",
        ReportTab::Habits => "habits",
        ReportTab::Leeches => "leeches",
        ReportTab::Workload => "workload",
        ReportTab::Bio => "bio",
    }
}
