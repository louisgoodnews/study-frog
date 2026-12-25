//! The Size and density group of the appearance settings: interface size, text size and density.

use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// A drop-down of percentages; returns the one picked, if any.
fn percent_box(
    ui: &mut egui::Ui,
    lang: &LangState,
    id: &str,
    name: &str,
    steps: &[u16],
    current: u16,
) -> Option<u16> {
    let mut picked = None;
    let cur_s = current.to_string();
    let cur_label = label_args(lang, "ui-settings-app-percent", &[("percent", &cur_s)]);
    let r = egui::ComboBox::from_id_salt(id)
        .selected_text(cur_label)
        .show_ui(ui, |ui| {
            for s in steps {
                let s_str = s.to_string();
                let item_label =
                    label_args(lang, "ui-settings-app-percent", &[("percent", &s_str)]);
                if ui.selectable_label(current == *s, item_label).clicked() {
                    picked = Some(*s);
                }
            }
        });
    r.response
        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, name));
    picked
}

/// The Size and density group: interface size, text size and density.
pub(crate) fn size_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let a = &state.app.appearance;
    let lang = &state.lang;
    let title = label(lang, "ui-settings-app-size-title");
    group(ui, &title, |ui| {
        ui.horizontal(|ui| {
            let iface = label(lang, "ui-settings-app-interface-size");
            ui.label(iface.as_ref());
            if let Some(z) = percent_box(ui, lang, "Interface size", &iface, &ZOOMS, a.zoom) {
                send(out, AppearanceMsg::Zoom(z));
            }
            if ui
                .button(label(lang, "ui-settings-app-zoom-smaller"))
                .on_hover_text(label(lang, "ui-settings-app-zoom-smaller-hint"))
                .clicked()
            {
                send(out, AppearanceMsg::ZoomStep(-1));
            }
            if ui
                .button(label(lang, "ui-settings-app-zoom-larger"))
                .on_hover_text(label(lang, "ui-settings-app-zoom-larger-hint"))
                .clicked()
            {
                send(out, AppearanceMsg::ZoomStep(1));
            }
            if ui
                .button(label(lang, "ui-settings-app-zoom-reset"))
                .on_hover_text(label(lang, "ui-settings-app-zoom-reset-hint"))
                .clicked()
            {
                send(out, AppearanceMsg::ZoomReset);
            }
        });
        ui.weak(label(lang, "ui-settings-app-zoom-note"));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let text_sz = label(lang, "ui-settings-app-text-size");
            ui.label(text_sz.as_ref());
            if let Some(t) = percent_box(ui, lang, "Text size", &text_sz, &TEXT_SIZES, a.text) {
                send(out, AppearanceMsg::Text(t));
            }
        });
        ui.weak(label(lang, "ui-settings-app-text-size-note"));
        ui.add_space(6.0);
        let density_label = label(lang, "ui-settings-app-density");
        ui.label(density_label.as_ref());
        let compact = label(lang, "ui-settings-app-density-compact");
        let comfortable = label(lang, "ui-settings-app-density-comfortable");
        let spacious = label(lang, "ui-settings-app-density-spacious");
        let options = [
            (Density::Compact, compact.as_ref()),
            (Density::Comfortable, comfortable.as_ref()),
            (Density::Spacious, spacious.as_ref()),
        ];
        if let Some(d) = choice(ui, &density_label, a.density, &options) {
            send(out, AppearanceMsg::Density(d));
        }
    });
}
