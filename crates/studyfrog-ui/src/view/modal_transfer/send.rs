use super::*;
use crate::model::ui_language::label;

/// Pushes a transfer message, wrapped as a library message, onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: TransferMsg) {
    out.push(Msg::Library(LibraryMsg::Transfer(m)));
}

/// Draws the drop-down that picks what an export covers or where an import goes: the whole library or a stack.
pub(in super::super) fn scope_menu(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    is_export: bool,
) {
    let lang = &state.lang;
    let stacks: Vec<_> = state
        .vault
        .iter()
        .flat_map(|v| v.overview.stacks.iter())
        .collect();
    let (none_key, name_key) = if is_export {
        ("ui-modals-export-whole", "ui-modals-export-what")
    } else {
        ("ui-modals-import-as-file", "ui-modals-import-into")
    };
    let none = label(lang, none_key);
    let current = state
        .transfer
        .scope
        .as_ref()
        .and_then(|f| stacks.iter().find(|s| s.folder == *f))
        .map_or_else(|| none.clone().into_owned(), |s| s.title.clone());
    ComboBox::from_label(label(lang, name_key))
        .selected_text(current)
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(state.transfer.scope.is_none(), none.as_ref())
                .clicked()
            {
                send(out, TransferMsg::Scope(None));
            }
            for s in &stacks {
                if ui
                    .selectable_label(state.transfer.scope.as_deref() == Some(&s.folder), &s.title)
                    .clicked()
                {
                    send(out, TransferMsg::Scope(Some(s.folder.clone())));
                }
            }
        });
}

/// Draws the export mode choice, default without scheduling or advanced with it, with the export and cancel buttons.
pub(in super::super) fn mode_question(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &state.transfer;
    let lang = &state.lang;
    ui.add_space(8.0);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(label(lang, "ui-modals-export-mode-title"))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        ui.add_space(6.0);
        if ui
            .radio(!t.scheduling, label(lang, "ui-modals-export-mode-default"))
            .clicked()
        {
            send(out, TransferMsg::Mode(false));
        }
        if ui
            .radio(t.scheduling, label(lang, "ui-modals-export-mode-advanced"))
            .clicked()
        {
            send(out, TransferMsg::Mode(true));
        }
        if t.scheduling {
            ui.add_space(4.0);
            ui.weak(label(lang, "ui-modals-export-mode-advanced-note"));
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui
                .add(
                    egui::Button::new(label(lang, "ui-modals-export-submit"))
                        .min_size(vec2(100.0, 32.0)),
                )
                .on_hover_text(label(lang, "ui-modals-export-submit-hint"))
                .clicked()
            {
                send(out, TransferMsg::Export);
            }
            ui.add_space(6.0);
            if ui
                .add(egui::Button::new(label(lang, "ui-modals-back")).min_size(vec2(80.0, 32.0)))
                .on_hover_text(label(lang, "ui-modals-export-back-hint"))
                .clicked()
            {
                send(out, TransferMsg::BackToExport);
            }
        });
    });
}
