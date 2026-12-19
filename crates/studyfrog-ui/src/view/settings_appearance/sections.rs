//! The language, sample and defaults sections of the appearance settings.
use super::*;

use crate::model::native_names::native_name;
use crate::model::ui_language::{LanguageMsg, label};

/// The narrowest a language cell may be, so the longest name fits; the cells share the card's width.
const CELL_MIN: f32 = 150.0;

/// The interface language: a caption and a card with one cell per language of the catalogue, and one to follow the
/// operating system (TASK-0371). The cells fill the card's width, not the reading measure, so the choices spread
/// across the row. A choice is saved at once and the labels change on the next frame.
pub(in crate::view) fn language_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let title = label(&state.lang, "settings-language-title");
    kit::caption(ui, &title);
    home_hero::card_spanning(ui, |ui| {
        let current = state.app.language.as_deref();
        let auto = label(&state.lang, "settings-language-auto");
        let width = ui.available_width();
        let cols = ((width / CELL_MIN).floor() as usize).max(1);
        let cell = (width - ui.spacing().item_spacing.x * (cols as f32 - 1.0)) / cols as f32;
        let mut cells = vec![(current.is_none(), auto.to_string(), None)];
        for &(tag, _) in state.lang.sources {
            cells.push((current == Some(tag), native_name(tag).to_owned(), Some(tag)));
        }
        egui::Grid::new("studyfrog-language-picker")
            .num_columns(cols)
            .spacing(ui.spacing().item_spacing)
            .show(ui, |ui| {
                for (i, (selected, name, value)) in cells.iter().enumerate() {
                    language_option(ui, *selected, name, *value, cell, out);
                    if (i + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
    });
}

/// One choice of the picker: selected or not, named "Language: `name`", filling a cell `width` wide, and a click sends
/// `value` (`None` is auto).
fn language_option(
    ui: &mut egui::Ui,
    selected: bool,
    name: &str,
    value: Option<&str>,
    width: f32,
    out: &mut Vec<Msg>,
) {
    let size = egui::vec2(width, ui.spacing().interact_size.y);
    let r = ui
        .add(egui::Button::selectable(selected, name).wrap().min_size(size))
        .on_hover_text(format!("Shows the interface in {name}."));
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Language: {name}")));
    if r.clicked() {
        out.push(Msg::Language(LanguageMsg::Choose(value.map(str::to_owned))));
    }
}

/// The sample block of the appearance settings: a few widgets in the current palette and text size.
pub(in crate::view) fn sample_section(_: &State, ui: &mut egui::Ui, _: &mut Vec<Msg>) {
    group(ui, "Sample", |ui| {
        let p = palette_of(ui);
        ui.label(
            RichText::new("A heading")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        ui.label("Body text with a link:");
        ui.hyperlink_to("a link", "https://example.org");
        ui.horizontal(|ui| {
            let _ = ui
                .button("A button")
                .on_hover_text("A sample button, to show the look.");
            let _ = kit::primary_button(ui, "The main action")
                .on_hover_text("A sample button, to show the look.");
            kit::pill(ui, "a status", p.success);
            kit::pill(ui, "a warning", p.warning);
            kit::pill(ui, "an error", p.danger);
        });
        kit::progress_with_text(ui, 0.4, "40 % of the sample", "Sample progress");
        ui.weak("Weak text for hints.");
    });
}

/// The restore button of the appearance settings: puts the colours, density and text size back to the defaults.
pub(in crate::view) fn defaults_section(_: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(6.0);
    if ui
        .button("Restore the default appearance")
        .on_hover_text("Puts the colours, density and text size back to the defaults.")
        .clicked()
    {
        send(out, AppearanceMsg::Defaults);
    }
}
