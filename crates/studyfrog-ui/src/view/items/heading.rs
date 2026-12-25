use super::*;
use crate::model::ui_language::label;

/// The page's heading: the stack's name, "Inbox" or "All items".
pub(in super::super) fn heading(state: &State) -> String {
    match &state.browser.selection {
        Selection::Stack(folder) => state
            .vault
            .as_ref()
            .and_then(|v| v.overview.stacks.iter().find(|s| s.folder == *folder))
            .map_or_else(|| folder.clone(), |s| s.title.clone()),
        Selection::Inbox => label(&state.lang, "ui-items-inbox").into_owned(),
        Selection::Nothing => label(&state.lang, "ui-items-heading-all").into_owned(),
    }
}

/// Whether an extension offers a way to add cards from a file or type, and a stack is open to add
/// them to.
pub(in super::super) fn can_add_from_extension(state: &State) -> bool {
    let ext = &state.extensions;
    matches!(state.browser.selection, Selection::Stack(_))
        && !(ext.card_types.is_empty() && ext.importers.is_empty())
}

/// The search field, the count, the column menu and the table of items.
pub(in super::super) fn list(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        crate::view::library_search::draw(state, ui, out);
        ui.horizontal_wrapped(|ui| {
            ui.label(crate::view::library_table::count_line(state));
            crate::view::library_table::column_menu(state, ui, out);
            crate::view::library_bulk::filters_menu(state, ui, out);
            let scope = match &state.browser.selection {
                Selection::Stack(folder) => Some(folder.clone()),
                _ => None,
            };
            let lang = &state.lang;
            ui.menu_button(label(lang, "ui-items-list-more"), |ui| {
                if ui
                    .button(label(lang, "ui-items-export"))
                    .on_hover_text(label(lang, "ui-items-export-hint"))
                    .clicked()
                {
                    let open = crate::transfer_ui::TransferMsg::Open(
                        crate::transfer_ui::Tab::Export,
                        scope.clone(),
                    );
                    out.push(Msg::Library(crate::library_ui::LibraryMsg::Transfer(open)));
                    ui.close();
                }
                if can_add_from_extension(state)
                    && ui
                        .button(label(lang, "ui-items-add-extension"))
                        .on_hover_text(label(lang, "ui-items-add-extension-hint"))
                        .clicked()
                {
                    out.push(Msg::Modal(crate::modal::ModalMsg::OpenImport));
                    ui.close();
                }
                crate::view::library_keys::button(state, ui, out);
            })
            .response
            .on_hover_text(label(lang, "ui-items-more-options-hint"));
        });
    });
    ui.add_space(6.0);
    crate::view::library_keys::confirm_bar(state, ui, out);
    crate::view::library_bulk::bar(state, ui, out);
    home_hero::card(ui, |ui| {
        ui.allocate_ui(
            egui::vec2(
                ui.available_width(),
                (ui.available_height() - 16.0).max(260.0),
            ),
            |ui| {
                crate::view::library_table::draw(state, ui, out);
            },
        );
    });
}

/// Heading and the list of items; for a stack also its due date, status roll-up, PDFs and the new-card form.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if matches!(state.browser.selection, Selection::Stack(_)) {
        crate::view::stack_view::draw(state, ui, out);
        return;
    }
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            gradient_panel::panel(ui, 64.0, |ui, s| {
                ui.label(
                    RichText::new(heading(state))
                        .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                        .strong()
                        .color(s.gradient_text),
                );
            });
            ui.add_space(8.0);
            let stack = matches!(state.browser.selection, Selection::Stack(_));
            if stack {
                due_row(state, ui, out);
                crate::view::status_ui::summary(ui, &state.browser.status_counts);
                child_stacks(state, ui, out);
            }
            list(state, ui, out);
            if let Selection::Stack(folder) = &state.browser.selection {
                crate::view::library_pdfs::stack_section(state, folder, ui, out);
            }
        });
}
