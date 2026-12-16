//! The Source and Preview tabs of the import dialog: one pane is shown at a time, so the dialog stays short.

use eframe::egui;

/// The pane of the import dialog that is shown.
#[derive(Clone, Copy, PartialEq)]
pub enum Pane {
    /// The file or folder, its scope and the Preview button.
    Source,
    /// The analysed items, the duplicate policy and the Import action.
    Preview,
}

/// Remembers the chosen pane between frames.
#[allow(deprecated)] // a fixed key: `Id::unique` would give a new one each frame
fn pane_id() -> egui::Id {
    egui::Id::new("transfer-import-pane")
}

/// Asks for the Preview pane; it shows once an analysis exists.
pub fn show_preview(ui: &mut egui::Ui) {
    ui.data_mut(|d| d.insert_temp(pane_id(), Pane::Preview));
}

/// Draws the two tabs and returns the pane to draw; Preview is only enabled after an analysis.
pub fn tabs(ui: &mut egui::Ui, has_preview: bool) -> Pane {
    // With an analysis and no tab chosen yet, the Preview pane is the one to show.
    let saved: Option<Pane> = ui.data(|d| d.get_temp(pane_id()));
    let mut pane = match (has_preview, saved) {
        (false, _) => Pane::Source,
        (true, Some(chosen)) => chosen,
        (true, None) => Pane::Preview,
    };
    ui.horizontal(|ui| {
        for (p, label) in [(Pane::Source, "Source"), (Pane::Preview, "Preview")] {
            let enabled = has_preview || p == Pane::Source;
            let hint = match p {
                Pane::Source => "Pick the file or folder to import.",
                Pane::Preview => "Review the items found before importing.",
            };
            let button = egui::Button::selectable(pane == p, label);
            let response = ui.add_enabled(enabled, button).on_hover_text(hint);
            if p == Pane::Preview {
                // The visible text stays "Preview"; the tab's accessible name differs so that
                // `studyfrog ctl ui click Preview` reaches the Preview button alone.
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, enabled, "Preview pane")
                });
            }
            if response.clicked() {
                pane = p;
                ui.data_mut(|d| d.insert_temp(pane_id(), p));
            }
        }
    });
    pane
}
