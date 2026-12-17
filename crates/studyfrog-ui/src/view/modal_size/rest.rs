use super::*;

/// A grip at the lower left that widens the dialog when dragged, or with the arrow keys when focused.
pub(crate) fn grip(kind: NewKind, ui: &mut egui::Ui) {
    let (rect, r) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click_and_drag());
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "::",
        egui::FontId::monospace(14.0),
        ui.visuals().weak_text_color(),
    );
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Resize the dialog"));
    let key = ui.input(|i| {
        i.key_pressed(egui::Key::ArrowRight) as i8 - i.key_pressed(egui::Key::ArrowLeft) as i8
    });
    let step = if r.has_focus() {
        f32::from(key) * 40.0
    } else {
        0.0
    };
    let drag = if r.dragged() {
        r.drag_delta().x * 2.0
    } else {
        0.0
    };
    if step != 0.0 || drag != 0.0 {
        let now = width(ui.ctx(), kind);
        set_width(ui.ctx(), kind, now + step + drag);
    }
}

/// Compact redesign card frame for modal sections without vertical bloat.
pub(crate) fn modal_card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let s = crate::theme::style::style_of(&crate::theme::palette_of(ui));
    egui::Frame::new()
        .fill(s.card)
        .stroke(egui::Stroke::new(1.0, s.card_edge))
        .corner_radius(egui::CornerRadius::same(crate::theme::style::CARD_RADIUS))
        .inner_margin(egui::Margin::same(8))
        .show(ui, add)
        .inner
}

/// 'Discard what you wrote?' banner shown when closing a dirty Create dialog.
pub(crate) fn discard_question(ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let warning = crate::theme::palette_of(ui).warning;
    ui.add_space(6.0);
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.colored_label(warning, "Discard what you wrote? It will be lost.");
        ui.horizontal(|ui| {
            let keep = ui
                .button("Keep editing")
                .on_hover_text("Goes back to editing without discarding.");
            if keep.clicked() {
                out.push(Msg::Modal(ModalMsg::KeepEditing));
            }
            let disc = ui
                .button("Discard")
                .on_hover_text("Throws away the changes and closes.");
            if disc.clicked() {
                out.push(Msg::Modal(ModalMsg::Discard));
            }
        });
    });
}

/// Non-blocking complexity hint shown when a WIP draft exceeds the user's retained average (EPIC-077).
pub(crate) fn complexity_banner(warning: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let color = crate::theme::palette_of(ui).warning;
    ui.add_space(4.0);
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(color, warning);
            if ui
                .small_button("Dismiss")
                .on_hover_text("Hides this complexity hint for the current draft.")
                .clicked()
            {
                out.push(Msg::Modal(ModalMsg::DismissComplexityWarning));
            }
        });
    });
}
