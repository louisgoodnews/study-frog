//! The reports headline (EPIC-070, STORY-0218): the title and the CSV exports on the gradient panel, then the tabs.

use eframe::egui::{self, RichText};

use crate::explorer_ui::{ExplorerMsg, ReportTab};
use crate::library_ui::LibraryMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::transfer_ui::TransferMsg;
use crate::view::gradient_panel;

/// The height of the headline panel, in points.
const HEADER_HEIGHT: f32 = 64.0;

/// The title and the two CSV exports, on the gradient panel.
pub fn headline(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Reports")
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
    let button = egui::Button::new("Export as CSV");
    let tip = "Write the reports as a CSV file into the exports folder of the vault.";
    if ui
        .add_enabled(state.vault.is_some(), button)
        .on_hover_text(tip)
        .clicked()
    {
        log_export("into the vault exports folder");
        out.push(Msg::Library(LibraryMsg::Transfer(
            TransferMsg::ExportReport(false),
        )));
    }
    let pick = egui::Button::new("Save CSV to...");
    let tip = "Choose a folder and write the reports there as a CSV file.";
    if ui
        .add_enabled(state.vault.is_some(), pick)
        .on_hover_text(tip)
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

/// The tabs of the reports screen, each with its label and a hint describing its contents.
const TAB_ITEMS: &[crate::view::rail::Item<ReportTab>] = &[
    (
        ReportTab::Performance,
        "Performance",
        "Shows performance across stacks and items.",
    ),
    (
        ReportTab::Memory,
        "Memory and forecast",
        "Shows retention, answer times, survival curves and forecast.",
    ),
    (
        ReportTab::Familiarity,
        "Familiarity",
        "Shows familiarity distribution by stack and subject.",
    ),
    (
        ReportTab::Calibration,
        "Self-assessment",
        "Compares diary self-ratings with objective accuracy.",
    ),
    (
        ReportTab::Cognitive,
        "Cognitive profile",
        "Shows learning velocity, latency, semantic trend and difficulty.",
    ),
    (
        ReportTab::Runs,
        "Runs",
        "Lists past rehearsal and exam runs.",
    ),
    (
        ReportTab::Habits,
        "Habits",
        "Shows recall by hour, weekday and run fatigue.",
    ),
    (
        ReportTab::Leeches,
        "Leeches",
        "Lists struggling items and confused pairs.",
    ),
    (
        ReportTab::Workload,
        "Workload",
        "Shows simulated future workload, exam pacers and CMRR.",
    ),
    (
        ReportTab::Bio,
        "Bio",
        "Logs and correlates hydration, meals and sleep with recall.",
    ),
];

/// The tab strip. A click selects the tab; the report itself is drawn by `reports::draw`.
pub fn tabs(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if let Some(tab) = crate::view::rail::buttons(ui, TAB_ITEMS, state.explorer.tab) {
        studyfrog_logging::info!("report tab selected: {}", tab_name(tab));
        out.push(Msg::Explorer(ExplorerMsg::Tab(tab)));
    }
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
