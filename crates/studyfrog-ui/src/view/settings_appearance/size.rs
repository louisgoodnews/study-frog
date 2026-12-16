//! The Size and density group of the appearance settings: interface size, text size and density.

use super::*;

/// A drop-down of percentages; returns the one picked, if any.
fn percent_box(ui: &mut egui::Ui, name: &str, steps: &[u16], current: u16) -> Option<u16> {
    let mut picked = None;
    let r = egui::ComboBox::from_id_salt(name)
        .selected_text(format!("{current} %"))
        .show_ui(ui, |ui| {
            for s in steps {
                if ui
                    .selectable_label(current == *s, format!("{s} %"))
                    .clicked()
                {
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
    group(ui, "Size and density", |ui| {
        ui.horizontal(|ui| {
            ui.label("Interface size");
            if let Some(z) = percent_box(ui, "Interface size", &ZOOMS, a.zoom) {
                send(out, AppearanceMsg::Zoom(z));
            }
            if ui
                .button("Smaller")
                .on_hover_text("Makes the text smaller.")
                .clicked()
            {
                send(out, AppearanceMsg::ZoomStep(-1));
            }
            if ui
                .button("Larger")
                .on_hover_text("Makes the text larger.")
                .clicked()
            {
                send(out, AppearanceMsg::ZoomStep(1));
            }
            if ui
                .button("100 %")
                .on_hover_text("Sets the zoom to 100 percent.")
                .clicked()
            {
                send(out, AppearanceMsg::ZoomReset);
            }
        });
        ui.weak("Everything gets larger or smaller. Ctrl and plus, Ctrl and minus and Ctrl and 0 do the same anywhere.");
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Text size");
            if let Some(t) = percent_box(ui, "Text size", &TEXT_SIZES, a.text) {
                send(out, AppearanceMsg::Text(t));
            }
        });
        ui.weak("Only the text, on top of the interface size.");
        ui.add_space(6.0);
        ui.label("Density");
        let options = [
            (Density::Compact, "Compact"),
            (Density::Comfortable, "Comfortable"),
            (Density::Spacious, "Spacious"),
        ];
        if let Some(d) = choice(ui, "Density", a.density, &options) {
            send(out, AppearanceMsg::Density(d));
        }
    });
}
