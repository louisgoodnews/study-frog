//! The Filters menu of the library bar: saved filters and saving the current filter.

use eframe::egui;

use crate::library_bulk::BulkMsg;
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::view::widgets::text_field;

use super::send;

/// The Filters menu: the saved filters (open or remove) and a field to save the current one.
pub fn filters_menu(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lib = &state.library;
    let lang = &state.lang;
    ui.menu_button(label(lang, "library-bulk-filters").as_ref(), |ui| {
        if let Some(why) = &lib.filters_problem {
            ui.label(why);
        }
        if lib.filters.is_empty() {
            ui.weak(label(lang, "library-bulk-no-filters").into_owned());
        }
        for f in &lib.filters {
            ui.horizontal(|ui| {
                if ui
                    .button(&f.name)
                    .on_hover_text(label(lang, "library-bulk-open-filter-hint").into_owned())
                    .clicked()
                {
                    send(out, BulkMsg::OpenFilter(f.name.clone()));
                    ui.close();
                }
                let remove_text =
                    label_args(lang, "library-bulk-remove-filter", &[("name", &f.name)]);
                if ui
                    .small_button(remove_text)
                    .on_hover_text(label(lang, "library-bulk-remove-filter-hint").into_owned())
                    .clicked()
                {
                    send(out, BulkMsg::DeleteFilter(f.name.clone()));
                }
            });
        }
        ui.separator();
        let name_label = label(lang, "library-bulk-filter-name");
        if let Some(text) = text_field(ui, name_label.as_ref(), &lib.filter_name, "", 1) {
            send(out, BulkMsg::FilterName(text));
        }
        if ui
            .button(label(lang, "library-bulk-save-filter").as_ref())
            .on_hover_text(label(lang, "library-bulk-save-filter-hint").into_owned())
            .clicked()
        {
            send(out, BulkMsg::SaveFilter);
        }
    })
    .response
    .on_hover_text(label(lang, "library-bulk-filters-hint").into_owned());
}
