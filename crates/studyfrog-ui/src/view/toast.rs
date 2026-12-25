//! In-app notifications that can be clicked. They sit at the bottom right, just above the status bar, so
//! they never cover the header actions or a page's primary button at the top (the Day view's "+ Add
//! session", STORY-0170 and BUG-0036).

use eframe::egui::{self, Align2, Button, Order, vec2};

use crate::modal::ModalMsg;
use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::state::State;
use crate::view::icons::{Glyph, icon_button};

/// The widest a toast is drawn, in points: narrow enough to stay clear of the step bars.
const TOAST_WIDTH: f32 = 340.0;
/// The gap above the status bar, so the stack does not sit on its text.
const ABOVE_STATUS_BAR: f32 = 44.0;

/// The toasts, newest at the bottom of their stack.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if state.toasts.is_empty() || state.modal.is_some() {
        return;
    }
    let lang = &state.lang;
    egui::Area::new(egui::Id::unique("toasts"))
        .order(Order::Foreground)
        .anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, -ABOVE_STATUS_BAR))
        .show(ui.ctx(), |ui| {
            ui.set_max_width(TOAST_WIDTH);
            for (i, toast) in state.toasts.iter().enumerate() {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let text = format!("{}\n{}", toast.title, toast.detail);
                        let card = Button::new(text).min_size(vec2(300.0, 54.0)).wrap();
                        if ui
                            .add(card)
                            .on_hover_text(label(lang, "ui-modals-toast-open-hint"))
                            .clicked()
                        {
                            out.push(Msg::Modal(ModalMsg::ToastClicked(i)));
                        }
                        if icon_button(
                            ui,
                            Glyph::Close,
                            &label(lang, "ui-modals-toast-dismiss-a11y"),
                            false,
                        )
                        .clicked()
                        {
                            out.push(Msg::Modal(ModalMsg::ToastDismissed(i)));
                        }
                    });
                });
            }
        });
}
