use super::*;
use crate::view::games::ui_text;

/// Draws the editor toolbar: Back, the key, the path, the save status, the source jump, the extract button and the More actions menu.
pub(in super::super) fn toolbar(e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let dirty = is_dirty(e);
    ui.horizontal(|ui| {
        if ui
            .button(ui_text("ui-editor-toolbar-back"))
            .on_hover_text(ui_text("ui-editor-toolbar-back-hint"))
            .clicked()
        {
            out.push(Msg::Editor(MsgEditor::CloseEditor));
        }
        key_pill(e, ui);
        let path_w = (ui.available_width() - 220.0).max(80.0);
        ui.allocate_ui_with_layout(
            egui::vec2(path_w, 22.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                crate::view::kit::hscroll(ui, ("editor-path", e.uid), |ui| {
                    ui.label(RichText::new(&e.path).color(palette_of(ui).text_weak));
                });
            },
        );
        status(e, dirty, ui);
        if let Some(source) = studyfrog_md::extra::extra_value(&e.doc, "source") {
            crate::view::pdf_split::jump_button(&source, ui, out);
        }
        crate::view::extract_panel::button(e, ui, out);
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            ui.menu_button(ui_text("ui-editor-toolbar-more"), |ui| {
                if let Some(key) = key_of(e)
                    && ui
                        .button(ui_text("ui-editor-copy-key"))
                        .on_hover_text(ui_text("ui-editor-copy-key-clipboard-hint"))
                        .clicked()
                {
                    ui.ctx().copy_text(key);
                    ui.close();
                }
                if ui
                    .add_enabled(
                        dirty,
                        egui::Button::new(ui_text("ui-editor-toolbar-revert")),
                    )
                    .on_hover_text(ui_text("ui-editor-toolbar-revert-hint"))
                    .clicked()
                {
                    out.push(Msg::Editor(MsgEditor::RevertClicked));
                    ui.close();
                }
                if ui
                    .button(ui_text("ui-editor-toolbar-reload"))
                    .on_hover_text(ui_text("ui-editor-toolbar-reload-hint"))
                    .clicked()
                {
                    out.push(Msg::Editor(MsgEditor::ReloadClicked));
                    ui.close();
                }
                if ui
                    .button(ui_text("ui-editor-toolbar-export-pdf"))
                    .on_hover_text(ui_text("ui-editor-toolbar-export-pdf-hint"))
                    .clicked()
                {
                    out.push(Msg::Pdf(crate::pdf_types::PdfMsg::Export(
                        crate::pdf_export_types::PdfExportMsg::Open(
                            studyfrog_service::pdf_export::ExportTarget::SingleItem(e.uid),
                        ),
                    )));
                    ui.close();
                }
                if !matches!(e.doc, studyfrog_md::doc::Doc::Stack(_))
                    && ui
                        .button(ui_text("ui-editor-toolbar-delete"))
                        .on_hover_text(ui_text("ui-editor-toolbar-delete-hint"))
                        .clicked()
                {
                    out.push(Msg::Editor(MsgEditor::Edit(EditAction::AskDelete(true))));
                    ui.close();
                }
            })
            .response
            .on_hover_text(ui_text("ui-editor-toolbar-more-hint"));
            if e.conflict
                && ui
                    .button(ui_text("ui-editor-toolbar-keep-mine"))
                    .on_hover_text(ui_text("ui-editor-toolbar-keep-mine-hint"))
                    .clicked()
            {
                out.push(Msg::Editor(MsgEditor::KeepMineClicked));
            }
        });
    });
}

/// The item's title on the gradient panel (EPIC-073, STORY-0234; full column width per BUG-0059).
pub(in super::super) fn headline(e: &Editor, ui: &mut egui::Ui) {
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        let untitled;
        let shown = if e.form.title.trim().is_empty() {
            untitled = ui_text("ui-editor-untitled-item");
            untitled.as_str()
        } else {
            e.form.title.as_str()
        };
        let size = crate::typo::size(ui, crate::typo::Tier::Heading);
        ui.label(
            RichText::new(shown)
                .size(size)
                .strong()
                .color(s.gradient_text),
        );
    });
    ui.add_space(8.0);
}
