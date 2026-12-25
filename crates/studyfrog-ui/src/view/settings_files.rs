//! The application files section of the settings screen: where StudyFrog keeps its own files, and
//! how to read its log.

use eframe::egui::{self, RichText};
use studyfrog_config::paths::{AppPaths, LOG_JSON_FILE, LOG_TEXT_FILE};

use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::runtime::paths;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

/// The rows of the section: its label key and where it is.
fn rows(p: &AppPaths) -> [(&'static str, String); 6] {
    let show = |path: std::path::PathBuf| path.display().to_string();
    [
        ("ui-settings-files-app-home", show(p.root.clone())),
        ("ui-settings-files-settings-keys", show(p.config.clone())),
        ("ui-settings-files-language-models", show(p.models.clone())),
        ("ui-settings-files-logs", show(p.logs.clone())),
        (
            "ui-settings-files-text-log",
            show(p.logs.join(LOG_TEXT_FILE)),
        ),
        (
            "ui-settings-files-json-log",
            show(p.logs.join(LOG_JSON_FILE)),
        ),
    ]
}

/// The section. The logs button is always shown: without a known home it answers with the error.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let weak = palette_of(ui).text_weak;
    kit::section(ui, &label(lang, "ui-settings-files-title"));
    match paths() {
        Some(p) => grid(ui, lang, &p),
        None => {
            ui.label(RichText::new(label(lang, "ui-settings-files-no-home")).color(weak));
        }
    }
    let open = ui
        .button(label(lang, "ui-settings-files-open-logs"))
        .on_hover_text(label(lang, "ui-settings-files-open-logs-hint"));
    if open.clicked() {
        out.push(Msg::Logs(crate::logs_ui::LogsMsg::Open));
    }
    kit::measured(ui, |ui| {
        ui.label(RichText::new(label(lang, "ui-settings-files-cli-note")).color(weak));
    });
}

/// The rows as a grid of name, copy button and path.
fn grid(ui: &mut egui::Ui, lang: &LangState, p: &AppPaths) {
    egui::Grid::new("application-files")
        .num_columns(3)
        .show(ui, |ui| {
            for (name_key, path) in rows(p) {
                ui.label(label(lang, name_key));
                // The button comes before the path, so a long path never pushes it off the screen.
                if ui
                    .small_button(label(lang, "ui-settings-files-copy"))
                    .on_hover_text(label(lang, "ui-settings-files-copy-hint"))
                    .clicked()
                {
                    ui.ctx().copy_text(path.clone());
                }
                ui.label(RichText::new(&path).monospace());
                ui.end_row();
            }
        });
}
