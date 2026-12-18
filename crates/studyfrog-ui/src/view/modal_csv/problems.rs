use super::*;

/// Draws the list of CSV problems, with a Fix button when the problems can be fixed.
pub(in super::super) fn problems(info: &CsvInfo, can_fix: bool, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let n = info.problems.len();
    ui.colored_label(
        ui.visuals().error_fg_color,
        format!("{n} problem(s); those rows are left out:"),
    );
    egui::ScrollArea::vertical()
        .id_salt("csv-problems")
        .max_height(110.0)
        .show(ui, |ui| {
            for p in info.problems.iter().take(SHOWN_PROBLEMS) {
                ui.label(problem_text(p));
            }
            if n > SHOWN_PROBLEMS {
                ui.weak(format!(
                    "… and {} more (all are in the message for the AI)",
                    n - SHOWN_PROBLEMS
                ));
            }
        });
    if ui
        .button("Copy the problems for the AI")
        .on_hover_text("Copies the problems found, to paste into the assistant.")
        .clicked()
    {
        ui.ctx().copy_text(ai_message(CSV_LAYOUT, &info.problems));
    }
    if can_fix
        && ui
            .button("Ask the assistant to fix these")
            .on_hover_text("Shows the message first; it is sent only when you press Send.")
            .clicked()
    {
        out.push(Msg::Prompts(PromptsMsg::Run(PromptRunMsg::AskToFix)));
    }
}

/// The settings, the first rows and the problems of a CSV or TSV file.
pub fn settings(info: &CsvInfo, can_fix: bool, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    egui::CollapsingHeader::new("How the file is read (CSV)")
        .id_salt("csv-settings")
        .default_open(true)
        .show(ui, |ui| {
            choices(info, ui, out);
            rows(info, ui);
            if !info.problems.is_empty() {
                problems(info, can_fix, ui, out);
            }
        });
}
