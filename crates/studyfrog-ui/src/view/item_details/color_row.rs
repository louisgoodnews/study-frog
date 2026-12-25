//! The Color row of the Properties tab (STORY-0097, STORY-0123): None, the palette swatches, a
//! colour picker and a `#RRGGBB` field for any other colour.
use crate::msg::MsgEditor;

use eframe::egui::{self, Button, Role, Stroke, WidgetInfo, vec2};
use studyfrog_core::item_color::{PALETTE, color_hex, color_rgb, normalize_color};

use crate::editor::Editor;
use crate::item_look::swatch;
use crate::msg::{EditAction, Msg};
use crate::theme::palette_of;
use crate::view::image::placeholder;

/// Pushes an edit that sets the item colour, or clears it when no colour is given.
fn set(out: &mut Vec<Msg>, color: Option<String>) {
    out.push(Msg::Editor(MsgEditor::Edit(EditAction::Color(color))));
}

/// One palette colour as a round swatch, ringed when chosen, named "Color: Sage" for screen readers.
fn chip(ui: &mut egui::Ui, (word, label): (&str, &str), chosen: bool) -> bool {
    let Some(fill) = swatch(word) else {
        return false;
    };
    let ring = if chosen { palette_of(ui).text } else { fill };
    let button = Button::new("")
        .fill(fill)
        .stroke(Stroke::new(if chosen { 2.5 } else { 1.0 }, ring))
        .corner_radius(11)
        .min_size(vec2(22.0, 22.0));
    let r = ui.add(button).on_hover_text(label);
    let a11y = placeholder("ui-items-color-swatch-a11y", &[("color", label)]);
    r.widget_info(|| WidgetInfo::selected(Role::Button, true, chosen, a11y.clone()));
    r.clicked()
}

/// The `#RRGGBB` field; what is typed is kept while it is not yet a colour.
fn hex_field(e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let id = ui.make_persistent_id(("item-color-hex", e.uid));
    let current = e.form.color.as_deref().and_then(color_rgb).map(color_hex);
    let stored: Option<(Option<String>, String)> = ui.data(|d| d.get_temp(id));
    let mut text = match stored {
        Some((was, draft)) if was == current => draft,
        _ => current.clone().unwrap_or_default(),
    };
    let width = ui.available_width().clamp(108.0, 140.0);
    let r = ui.add(
        egui::TextEdit::singleline(&mut text)
            .hint_text(placeholder("ui-items-color-hex-hint", &[]))
            .desired_width(width),
    );
    let a11y = placeholder("ui-items-color-hex-a11y", &[]);
    r.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, a11y.clone()));
    let valid = normalize_color(&text).filter(|v| v.starts_with('#'));
    if r.changed()
        && let Some(v) = valid.clone()
    {
        set(out, Some(v));
    }
    let shown = if r.changed() {
        valid.or(current)
    } else {
        current
    };
    ui.data_mut(|d| d.insert_temp(id, (shown, text)));
}

/// The row.
pub fn draw(e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(placeholder("ui-items-color-label", &[]));
    let chosen = e.form.color.as_deref();
    ui.horizontal_wrapped(|ui| {
        let none = ui.selectable_label(chosen.is_none(), placeholder("ui-items-color-none", &[]));
        let none_a11y = placeholder("ui-items-color-none-a11y", &[]);
        none.widget_info(|| WidgetInfo::labeled(Role::Button, true, none_a11y.clone()));
        if none.clicked() {
            set(out, None);
        }
        for (word, label, _) in PALETTE {
            if chip(ui, (word, label), chosen == Some(word)) {
                set(out, Some(word.to_owned()));
            }
        }
    });
    ui.horizontal(|ui| {
        let mut rgb = chosen.and_then(color_rgb).unwrap_or([0x80, 0x80, 0x80]);
        let picker = egui::color_picker::color_edit_button_srgb(ui, &mut rgb);
        let pick_a11y = placeholder("ui-items-color-pick-a11y", &[]);
        picker.widget_info(|| WidgetInfo::labeled(Role::Button, true, pick_a11y.clone()));
        if picker.changed() {
            set(out, Some(color_hex(rgb)));
        }
        hex_field(e, ui, out);
    });
}
