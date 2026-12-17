mod more;
pub use more::*;

use super::*;

/// Draws the export tab: the mode question while the mode is being chosen, otherwise the scope, the format and the export options.
pub(in crate::view::modal_transfer) fn export_tab(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let t = &state.transfer;
    if t.choosing_mode {
        mode_question(state, ui, out);
        return;
    }
    ui.add_space(6.0);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new("Export Library or Stack")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        ui.add_space(8.0);
        scope_menu(state, ui, out, "Export");
        ui.add_space(8.0);
        ui.label(RichText::new("Choose export format:").strong());
        ui.horizontal_wrapped(|ui| {
            for (f, label) in [
                (Format::Json, "JSON with pictures (zip)"),
                (Format::Toml, "TOML"),
                (Format::Ron, "RON"),
                (Format::Csv, "CSV (cards and questions)"),
                (Format::Markdown, "Markdown files (zip)"),
            ] {
                if ui.selectable_label(t.format == f, label).clicked() {
                    send(out, TransferMsg::Format(f));
                }
            }
        });
        ui.add_space(4.0);
        let note = match t.format {
            Format::Markdown => "Markdown files (import as an Obsidian vault or open directly).",
            _ => "Can be imported back into StudyFrog.",
        };
        ui.label(RichText::new(note).small().color(palette_of(ui).text_weak));
        ui.add_space(8.0);
        if let Some(text) = text_field(
            ui,
            "Write to folder",
            &t.destination,
            "/path/to/a/folder",
            1,
        ) {
            send(out, TransferMsg::Destination(text));
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui
                .add(egui::Button::new("Choose folder…").min_size(vec2(120.0, 32.0)))
                .on_hover_text("Opens a dialog to pick a folder.")
                .clicked()
            {
                send(out, TransferMsg::Browse(false, true));
            }
            ui.add_space(6.0);
            if ui
                .add_enabled(
                    !t.busy,
                    egui::Button::new("Export…").min_size(vec2(100.0, 32.0)),
                )
                .on_hover_text(
                    "Opens the export dialog: choose a format and where to write the file.",
                )
                .clicked()
            {
                send(out, TransferMsg::AskMode);
            }
            ui.add_space(6.0);
            if ui
                .add(egui::Button::new("Export to PDF…").min_size(vec2(120.0, 32.0)))
                .on_hover_text("Writes this as a PDF file you choose.")
                .clicked()
            {
                let target = studyfrog_service::pdf_export::ExportTarget::Stack(
                    t.scope.clone().unwrap_or_default(),
                );
                out.push(Msg::Pdf(crate::pdf_types::PdfMsg::Export(
                    crate::pdf_export_types::PdfExportMsg::Open(target),
                )));
            }
        });
    });
}
