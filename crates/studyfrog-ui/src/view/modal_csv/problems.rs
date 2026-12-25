use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// Draws the list of CSV problems, with a Fix button when the problems can be fixed.
pub(in super::super) fn problems(
    info: &CsvInfo,
    can_fix: bool,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let n = info.problems.len();
    let count_str = n.to_string();
    ui.colored_label(
        ui.visuals().error_fg_color,
        label_args(
            lang,
            "ui-modals-csv-problems-count",
            &[("count", &count_str)],
        ),
    );
    egui::ScrollArea::vertical()
        .id_salt("csv-problems")
        .max_height(110.0)
        .show(ui, |ui| {
            for p in info.problems.iter().take(SHOWN_PROBLEMS) {
                ui.label(problem_text(p));
            }
            if n > SHOWN_PROBLEMS {
                let more = (n - SHOWN_PROBLEMS).to_string();
                ui.weak(label_args(
                    lang,
                    "ui-modals-csv-problems-more",
                    &[("count", &more)],
                ));
            }
        });
    if ui
        .button(label(lang, "ui-modals-csv-copy-ai"))
        .on_hover_text(label(lang, "ui-modals-csv-copy-ai-hint"))
        .clicked()
    {
        ui.ctx().copy_text(ai_message(CSV_LAYOUT, &info.problems));
    }
    if can_fix
        && ui
            .button(label(lang, "ui-modals-csv-ask-fix"))
            .on_hover_text(label(lang, "ui-modals-csv-ask-fix-hint"))
            .clicked()
    {
        out.push(Msg::Prompts(PromptsMsg::Run(PromptRunMsg::AskToFix)));
    }
}

/// Draws the first sample rows of the CSV file as a grid.
pub(in super::super) fn rows(info: &CsvInfo, lang: &LangState, ui: &mut egui::Ui) {
    ui.add_space(6.0);
    ui.label(RichText::new(label(lang, "ui-modals-csv-sample-rows")).strong());
    egui::ScrollArea::both()
        .id_salt("csv-rows")
        .max_height(140.0)
        .show(ui, |ui| {
            egui::Grid::new("csv-first-rows")
                .striped(true)
                .spacing(eframe::egui::vec2(12.0, 6.0))
                .show(ui, |ui| {
                    for name in &info.sheet.names {
                        ui.strong(name);
                    }
                    ui.end_row();
                    for row in &info.sheet.first_rows {
                        for i in 0..info.sheet.names.len() {
                            let cell = row.get(i).map_or("", String::as_str);
                            ui.label(if cell.is_empty() { "–" } else { cell });
                        }
                        ui.end_row();
                    }
                });
        });
}

/// The settings, the first rows and the problems of a CSV or TSV file.
pub fn settings(
    info: &CsvInfo,
    can_fix: bool,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    egui::CollapsingHeader::new(label(lang, "ui-modals-csv-heading"))
        .id_salt("csv-settings")
        .default_open(true)
        .show(ui, |ui| {
            choices(info, lang, ui, out);
            rows(info, lang, ui);
            if !info.problems.is_empty() {
                problems(info, can_fix, lang, ui, out);
            }
        });
}
