use super::*;

/// Draws the delimiter, encoding and header choices of the CSV import.
pub(in crate::view::modal_csv) fn format_choices(
    info: &CsvInfo,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let s = &info.sheet;
    ComboBox::from_label("Delimiter")
        .selected_text(delimiter_name(s.delimiter))
        .show_ui(ui, |ui| {
            for (c, name) in DELIMITERS {
                if ui.selectable_label(s.delimiter == c, name).clicked() {
                    send(out, CsvChange::Delimiter(Some(c)));
                }
            }
        });
    ui.add_space(8.0);
    let encoding = if s.latin1 { "Latin-1" } else { "UTF-8" };
    ComboBox::from_label("Text encoding")
        .selected_text(encoding)
        .show_ui(ui, |ui| {
            for (latin1, name) in [(false, "UTF-8"), (true, "Latin-1")] {
                if ui.selectable_label(s.latin1 == latin1, name).clicked() {
                    send(out, CsvChange::Latin1(Some(latin1)));
                }
            }
        });
    ui.add_space(8.0);
    let mut header = s.header;
    if ui
        .checkbox(&mut header, "The first row names the columns")
        .changed()
    {
        send(out, CsvChange::Header(Some(header)));
    }
}

/// Draws the first sample rows of the CSV file as a grid.
pub(in crate::view::modal_csv) fn rows(info: &CsvInfo, ui: &mut egui::Ui) {
    ui.add_space(6.0);
    ui.label(RichText::new("Sample Rows:").strong());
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

/// Draws the list of CSV problems, with a Fix button when the problems can be fixed.
pub(in crate::view::modal_csv) fn problems(
    info: &CsvInfo,
    can_fix: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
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
