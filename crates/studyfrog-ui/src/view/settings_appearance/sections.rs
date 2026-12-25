//! The language, sample and defaults sections of the appearance settings.
use super::*;

use crate::model::native_names::native_name;
use crate::model::ui_language::{LangState, LanguageMsg, label, label_args};

/// The narrowest a language cell may be, so the longest name fits; the cells share the card's width.
const CELL_MIN: f32 = 150.0;

/// The interface language: a caption and a card with one cell per language of the catalogue, and one to follow the
/// operating system (TASK-0371). The cells fill the card's width, not the reading measure, so the choices spread
/// across the row. A choice is saved at once and the labels change on the next frame.
pub(in crate::view) fn language_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    crate::fonts::ensure_cjk(ui.ctx());
    let lang = &state.lang;
    let title = label(lang, "settings-language-title");
    kit::caption(ui, &title);
    home_hero::card_spanning(ui, |ui| {
        let current = state.app.language.as_deref();
        let auto = label(lang, "settings-language-auto");
        let width = ui.available_width();
        let cols = ((width / CELL_MIN).floor() as usize).max(1);
        let cell = (width - ui.spacing().item_spacing.x * (cols as f32 - 1.0)) / cols as f32;
        let mut cells = vec![(current.is_none(), auto.to_string(), None)];
        for &(tag, _) in lang.sources {
            cells.push((current == Some(tag), native_name(tag).to_owned(), Some(tag)));
        }
        egui::Grid::new("studyfrog-language-picker")
            .num_columns(cols)
            .spacing(ui.spacing().item_spacing)
            .show(ui, |ui| {
                for (i, choice) in cells.iter().enumerate() {
                    language_option(ui, lang, choice, cell, out);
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
    lang: &LangState,
    choice: &(bool, String, Option<&str>),
    width: f32,
    out: &mut Vec<Msg>,
) {
    let (selected, name, value) = (choice.0, choice.1.as_str(), choice.2);
    let size = egui::vec2(width, ui.spacing().interact_size.y);
    let hint = label_args(lang, "ui-settings-app-language-hint", &[("name", name)]);
    let a11y = label_args(lang, "ui-settings-app-language-a11y", &[("name", name)]);
    let r = ui
        .add(
            egui::Button::selectable(selected, name)
                .wrap()
                .min_size(size),
        )
        .on_hover_text(hint);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, a11y.clone()));
    if r.clicked() {
        out.push(Msg::Language(LanguageMsg::Choose(value.map(str::to_owned))));
    }
}

/// The sample block of the appearance settings: a few widgets in the current palette and text size.
pub(in crate::view) fn sample_section(state: &State, ui: &mut egui::Ui, _: &mut Vec<Msg>) {
    let lang = &state.lang;
    let title = label(lang, "ui-settings-app-sample-title");
    group(ui, &title, |ui| {
        let p = palette_of(ui);
        ui.label(
            RichText::new(label(lang, "ui-settings-app-sample-heading"))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        ui.label(label(lang, "ui-settings-app-sample-body"));
        ui.hyperlink_to(
            label(lang, "ui-settings-app-sample-link"),
            "https://example.org",
        );
        ui.horizontal(|ui| {
            let btn_hint = label(lang, "ui-settings-app-sample-button-hint");
            let _ = ui
                .button(label(lang, "ui-settings-app-sample-button"))
                .on_hover_text(btn_hint.as_ref());
            let _ = kit::primary_button(ui, &label(lang, "ui-settings-app-sample-primary"))
                .on_hover_text(btn_hint.as_ref());
            kit::pill(ui, &label(lang, "ui-settings-app-sample-status"), p.success);
            kit::pill(
                ui,
                &label(lang, "ui-settings-app-sample-warning"),
                p.warning,
            );
            kit::pill(ui, &label(lang, "ui-settings-app-sample-error"), p.danger);
        });
        let prog_text = label(lang, "ui-settings-app-sample-progress-text");
        let prog_a11y = label(lang, "ui-settings-app-sample-progress-a11y");
        kit::progress_with_text(ui, 0.4, &prog_text, &prog_a11y);
        ui.weak(label(lang, "ui-settings-app-sample-weak"));
    });
}

/// The restore button of the appearance settings: puts the colours, density and text size back to the defaults.
pub(in crate::view) fn defaults_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.add_space(6.0);
    if ui
        .button(label(lang, "ui-settings-app-defaults-btn"))
        .on_hover_text(label(lang, "ui-settings-app-defaults-hint"))
        .clicked()
    {
        send(out, AppearanceMsg::Defaults);
    }
}
