use super::*;

/// Draws the modal that opens or creates a vault.
pub(in crate::view::modal) fn vault(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    header(ui, out, |ui, _| {
        ui.strong("Open or create a vault");
    });
    ui.add_space(8.0);
    super::super::kit::card(ui, |ui| {
        ui.label(
            "A vault is a folder of Markdown files that StudyFrog reads and writes. Choose an existing folder, or an empty one to start a new vault.",
        );
        ui.add_space(6.0);
        if let Some(t) = text_field(
            ui,
            "Vault folder",
            &state.path_input,
            "/path/to/your/vault",
            1,
        ) {
            out.push(Msg::Vault(MsgVault::PathEdited(t)));
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let browse_btn = egui::Button::new("Choose folder…").min_size(egui::vec2(120.0, 28.0));
            if ui
                .add_enabled(!state.opening, browse_btn)
                .on_hover_text("Opens a dialog to pick a folder for the vault.")
                .clicked()
            {
                out.push(Msg::Vault(MsgVault::BrowseVaultClicked));
            }

            if ui
                .add_enabled(
                    !state.opening,
                    egui::Button::new(RichText::new("Open vault").color(p.on_accent).strong())
                        .fill(p.accent)
                        .min_size(egui::vec2(100.0, 28.0)),
                )
                .on_hover_text("Opens the vault in the folder you typed.")
                .clicked()
            {
                out.push(Msg::Vault(MsgVault::OpenVaultClicked));
            }

            if state.opening {
                ui.spinner();
                ui.weak("Opening and indexing…");
            }
        });
    });

    if !state.app.recent.is_empty() {
        ui.add_space(8.0);
        super::super::kit::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong("Recent vaults");
                super::super::kit::pill(ui, &format!("{}", state.app.recent.len()), p.text_weak);
            });
            ui.add_space(4.0);
            for path in &state.app.recent {
                let width = ui.available_width();

                if ui
                    .add_enabled(
                        !state.opening,
                        egui::Button::new(path.as_str()).min_size(egui::vec2(width, 26.0)),
                    )
                    .on_hover_text("Opens this recent vault.")
                    .clicked()
                {
                    out.push(Msg::Vault(MsgVault::OpenRecent(path.clone())));
                }
            }
        });
    }
}

/// Draws the Delete item dialog for the named item, with its confirm and cancel buttons.
pub(in crate::view::modal) fn delete_item_dialog(
    title: &str,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal(|ui| {
        ui.strong("Delete item");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icon_button(ui, Glyph::Close, "Close", false).clicked() {
                send(out, ModalMsg::Close);
            }
        });
    });
    ui.add_space(8.0);
    ui.label(format!(
        "Are you sure you want to delete \"{title}\"? This action cannot be undone."
    ));
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        let del = egui::Button::new(RichText::new("Delete").color(ui.visuals().error_fg_color));
        if ui
            .add(del)
            .on_hover_text("Deletes it for good, after you confirm.")
            .clicked()
        {
            send(out, ModalMsg::Close);
            out.push(Msg::Editor(MsgEditor::Edit(
                crate::msg::EditAction::ConfirmDelete,
            )));
        }
        if ui
            .button("Cancel")
            .on_hover_text("Closes this without making the change.")
            .clicked()
        {
            send(out, ModalMsg::Close);
        }
    });
}
