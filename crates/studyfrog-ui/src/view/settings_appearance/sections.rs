//! The language, sample and defaults sections of the appearance settings.
use super::*;

use crate::model::native_names::native_name;
use crate::model::ui_language::{LanguageMsg, label};

/// The interface language: a caption and a card with the languages of the catalogue table, and one to follow the
/// operating system (TASK-0371). A choice is saved at once and the labels change on the next frame.
pub(in crate::view) fn language_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let title = label(&state.lang, "settings-language-title");
    group(ui, &title, |ui| {
        let current = state.app.language.as_deref();
        let auto = label(&state.lang, "settings-language-auto");
        ui.horizontal_wrapped(|ui| {
            language_option(ui, current.is_none(), &auto, None, out);
            for &(tag, _) in state.lang.sources {
                language_option(ui, current == Some(tag), native_name(tag), Some(tag), out);
            }
        });
    });
}

/// One choice of the picker: selected or not, named "Language: `name`", and a click sends `value` (`None` is auto).
fn language_option(
    ui: &mut egui::Ui,
    selected: bool,
    name: &str,
    value: Option<&str>,
    out: &mut Vec<Msg>,
) {
    let r = ui.selectable_label(selected, name);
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
