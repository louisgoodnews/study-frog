use super::*;

/// The dialog's content.
pub fn transfer(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &state.transfer;

    gradient_panel::band(ui);
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.strong(
            RichText::new("Import and export")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
        );
        ui.add_space(8.0);
        let tabs = [
            (
                Tab::Export,
                "Export",
                "Writes the library or a stack to a file.",
            ),
            (
                Tab::Import,
                "Import",
                "Reads cards, notes or stacks from a file or folder.",
            ),
        ];
        for (tab, label, tip) in tabs {
            if ui
                .selectable_label(t.tab == tab, label)
                .on_hover_text(tip)
                .clicked()
            {
                send(out, TransferMsg::Tab(tab));
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .button("Cancel")
                .on_hover_text("Closes this without making the change.")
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
        Tab::Import => super::super::super::modal_transfer_import::import_tab(state, ui, out),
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
