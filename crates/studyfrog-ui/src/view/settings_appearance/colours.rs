//! The Colours and motion group of the appearance settings: accent swatches, contrast and motion.

use super::*;

/// One accent colour swatch, a filled circle with a ring when selected, that answers a click.
fn swatch(ui: &mut egui::Ui, accent: Accent, selected: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    let dark = ui.visuals().dark_mode;
    let fill = palette_with(
        dark,
        Look {
            accent,
            high_contrast: false,
        },
    )
    .accent;
    let ring = if selected {
        ui.visuals().text_color()
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().circle_filled(rect.center(), 11.0, fill);
    ui.painter()
        .circle_stroke(rect.center(), 14.0, Stroke::new(2.0, ring));
    let name = accent_name(accent);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Accent colour: {name}")));
    r.on_hover_text(name)
}

/// The Colours and motion group: the accent swatches, high contrast and reduced motion.
pub(crate) fn colours_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let a = &state.app.appearance;
    group(ui, "Colours and motion", |ui| {
        ui.label("Accent colour");
        ui.horizontal(|ui| {
            for c in ACCENT_LIST {
                if swatch(ui, c, a.accent == c).clicked() {
                    send(out, AppearanceMsg::Accent(c));
                }
            }
        });
        ui.add_space(6.0);
        let mut high = a.high_contrast;
        if ui.checkbox(&mut high, "High contrast").changed() {
            send(out, AppearanceMsg::HighContrast(high));
        }
        ui.weak("Text and borders stand out more.");
        let mut calm = a.reduced_motion;
        if ui.checkbox(&mut calm, "Reduce motion").changed() {
            send(out, AppearanceMsg::ReducedMotion(calm));
        }
        ui.weak("No fading or sliding.");
    });
}
