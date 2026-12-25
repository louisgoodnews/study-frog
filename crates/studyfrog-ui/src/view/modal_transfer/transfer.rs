use super::*;
use crate::model::ui_language::label;

/// The dialog's content.
pub fn transfer(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &state.transfer;
    let lang = &state.lang;

    gradient_panel::band(ui);
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.strong(
            RichText::new(label(lang, "ui-modals-transfer-title"))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
        );
        ui.add_space(8.0);
        let tabs = [
            (
                Tab::Export,
                "ui-modals-export-submit",
                "ui-modals-transfer-export-hint",
            ),
            (
                Tab::Import,
                "ui-modals-transfer-import-tab",
                "ui-modals-transfer-import-hint",
            ),
        ];
        for (tab, label_key, tip_key) in tabs {
            if ui
                .selectable_label(t.tab == tab, label(lang, label_key))
                .on_hover_text(label(lang, tip_key))
                .clicked()
            {
                send(out, TransferMsg::Tab(tab));
            }
        }
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if ui
                .button(label(lang, "common-cancel"))
                .on_hover_text(label(lang, "ui-modals-close-no-change-hint"))
                .clicked()
            {
                out.push(Msg::Modal(ModalMsg::Close));
            }
        });
    });

    ui.add_space(4.0);
    ui.separator();

    match t.tab {
        Tab::Export => export_tab(state, ui, out),
        Tab::Import => super::super::modal_transfer_import::import_tab(state, ui, out),
    }
    if t.busy {
        ui.add_space(8.0);
        ui.spinner();
    }
    if let Some(s) = &t.status {
        ui.add_space(8.0);
        ui.label(RichText::new(s).color(palette_of(ui).text_weak));
    }
}
