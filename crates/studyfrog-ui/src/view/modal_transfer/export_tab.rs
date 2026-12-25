use super::*;
use crate::model::ui_language::label;

/// Draws the export tab: the mode question while the mode is being chosen, otherwise the scope, the format and the export options.
pub(in super::super) fn export_tab(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &state.transfer;
    if t.choosing_mode {
        mode_question(state, ui, out);
        return;
    }
    let lang = &state.lang;
    ui.add_space(6.0);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(label(lang, "ui-modals-export-title"))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        ui.add_space(8.0);
        scope_menu(state, ui, out, true);
        ui.add_space(8.0);
        ui.label(RichText::new(label(lang, "ui-modals-export-choose-format")).strong());
        ui.horizontal_wrapped(|ui| {
            for (f, key) in [
                (Format::Json, "ui-modals-export-fmt-json"),
                (Format::Toml, "ui-modals-export-fmt-toml"),
                (Format::Ron, "ui-modals-export-fmt-ron"),
                (Format::Csv, "ui-modals-export-fmt-csv"),
                (Format::Markdown, "ui-modals-export-fmt-md"),
            ] {
                if ui
                    .selectable_label(t.format == f, label(lang, key))
                    .clicked()
                {
                    send(out, TransferMsg::Format(f));
                }
            }
        });
        ui.add_space(4.0);
        let note_key = match t.format {
            Format::Markdown => "ui-modals-export-note-md",
            _ => "ui-modals-export-note-other",
        };
        ui.label(
            RichText::new(label(lang, note_key))
                .small()
                .color(palette_of(ui).text_weak),
        );
        ui.add_space(8.0);
        let (dest_lbl, dest_hint) = (
            label(lang, "ui-modals-export-dest"),
            label(lang, "ui-modals-export-dest-hint"),
        );
        if let Some(text) = text_field(ui, &dest_lbl, &t.destination, &dest_hint, 1) {
            send(out, TransferMsg::Destination(text));
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui
                .add(
                    egui::Button::new(label(lang, "ui-modals-choose-folder"))
                        .min_size(vec2(120.0, 32.0)),
                )
                .on_hover_text(label(lang, "ui-modals-choose-folder-hint"))
                .clicked()
            {
                send(out, TransferMsg::Browse(false, true));
            }
            ui.add_space(6.0);
            if ui
                .add_enabled(
                    !t.busy,
                    egui::Button::new(label(lang, "ui-modals-export-btn"))
                        .min_size(vec2(100.0, 32.0)),
                )
                .on_hover_text(label(lang, "ui-modals-export-btn-hint"))
                .clicked()
            {
                send(out, TransferMsg::AskMode);
            }
            ui.add_space(6.0);
            if ui
                .add(
                    egui::Button::new(label(lang, "ui-modals-export-pdf-btn"))
                        .min_size(vec2(120.0, 32.0)),
                )
                .on_hover_text(label(lang, "ui-modals-export-pdf-btn-hint"))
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
