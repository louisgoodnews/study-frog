//! The top bar: sidebar toggle and vault switcher, brand, global search and Create, and the
//! notification, help, settings and profile buttons on the right. Menus open under their button.

use eframe::egui::{self, Align, Panel, Rect, vec2};

use crate::chrome::{ChromeMsg, Menu};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;

mod brand;
#[cfg(test)]
mod tests;
mod right;

use brand::brand_cluster;
use right::{help_button, right_cluster};

/// The height of the navigation bar, in points.
const HEIGHT: f32 = 40.0;
/// The width reserved for the left part of the navigation bar, in points.
const LEFT_WIDTH: f32 = 440.0;
/// The room the search keeps clear for the Create and Import buttons after it.
const TRAILING_W: f32 = 176.0;
/// Below this much room after the right-hand buttons, the header keeps only the sidebar toggle and the logo on
/// the left, and Import moves out of the way (BUG-0021: at 640 by 420 the items overlapped).
const NARROW_ROOM: f32 = 320.0;
/// The brand's width in the narrow header: the sidebar toggle and the logo.
const NARROW_LEFT_W: f32 = 72.0;
/// The room the middle of the header needs for the search at its minimum width, Create and Import, in points.
/// Below it the header is narrow, so Import moves to the Profile menu instead of overlapping the right-hand buttons
/// (GAP-014: at 800 by 900 the Import button ran under the Zen button).
const FULL_MIDDLE_W: f32 = 210.0;

/// Pushes a chrome message onto the output.
fn chrome(out: &mut Vec<Msg>, m: ChromeMsg) {
    out.push(Msg::Chrome(m));
}

/// The bar, then whichever menu is open. The right-hand buttons are laid out first and anchored to the window's
/// right edge, and the rest takes the room that is left, so nothing can push the window buttons out of the window.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let mut anchors: Vec<(Menu, Rect)> = Vec::new();
    let mut narrow = false;
    let rtl = crate::view::mirror::on(state);
    Panel::top("navbar").show(ui, |ui| {
        crate::view::mirror::within(ui, rtl, |ui| {
            super::window_frame::drag_area(ui, ui.max_rect());
            ui.horizontal(|ui| {
                let signed_in = state.vault.is_some();
                let row = vec2(ui.available_width(), HEIGHT);
                ui.allocate_ui_with_layout(
                    row,
                    crate::view::mirror::end(ui, egui::Align::Center),
                    |ui| {
                        super::window_frame::controls(state, ui, out);
                        ui.add_space(8.0);
                        if signed_in {
                            right_cluster(state, ui, out, &mut anchors);
                        } else {
                            help_button(state, ui, out);
                        }
                        ui.with_layout(crate::view::mirror::start(ui, Align::Center), |ui| {
                            narrow = left_and_middle(state, ui, out, &mut anchors);
                        });
                    },
                );
            });
        });
    });
    super::menus::draw(state, ui, &anchors, narrow, out);
}

/// The brand on the left and the search in the middle of the room that is left. Returns whether the header is
/// narrow, so the Profile menu lists Import.
fn left_and_middle(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    anchors: &mut Vec<(Menu, Rect)>,
) -> bool {
    let total = ui.available_width();
    let spacing = ui.spacing().item_spacing.x;
    let full_left = LEFT_WIDTH.min(total * 0.45);
    let narrow = total < NARROW_ROOM || total - full_left - spacing < FULL_MIDDLE_W;
    let left_w = if narrow {
        NARROW_LEFT_W.min(total)
    } else {
        full_left
    };
    let middle_w = (total - left_w - ui.spacing().item_spacing.x).max(0.0);
    let left_to_right = crate::view::mirror::start(ui, Align::Center);
    // A section keeps its full width even when its content is narrower, so the sections stay where they are.
    let section = |ui: &mut egui::Ui, w: f32, add: &mut dyn FnMut(&mut egui::Ui)| {
        ui.allocate_ui_with_layout(vec2(w, HEIGHT), left_to_right, |ui| {
            ui.set_min_size(vec2(w, HEIGHT));
            ui.set_max_width(w);
            add(ui);
        });
    };
    section(ui, left_w, &mut |ui| {
        brand_cluster(state, ui, out, anchors, narrow)
    });
    section(ui, middle_w, &mut |ui| {
        // The search, Create and Import are clipped to their room, so at a narrow width they do not draw over the
        // window buttons beside them.
        ui.set_clip_rect(ui.max_rect());
        if state.vault.is_some() {
            let search_w = (middle_w * 0.8 - TRAILING_W).clamp(60.0, 560.0);
            ui.add_space(((middle_w - search_w - TRAILING_W) / 2.0).max(0.0));
            super::menus_search::search_cluster(state, ui, out, search_w, narrow);
        }
    });
    narrow
}

/// The red count of unread notifications on the bell: a dot at its top right, with the number up to nine.
pub(super) fn unread_badge(ui: &mut egui::Ui, bell: Rect, n: usize) {
    let badge = egui::pos2(bell.right() - 4.0, bell.top() + 6.0);
    let p = palette_of(ui);
    ui.painter().circle_filled(badge, 7.0, p.danger);
    ui.painter().text(
        badge,
        egui::Align2::CENTER_CENTER,
        n.min(9).to_string(),
        egui::FontId::proportional(10.0),
        p.background,
    );
}

/// Open or close a top-bar menu.
pub(super) fn toggle(out: &mut Vec<Msg>, menu: Menu) {
    chrome(out, ChromeMsg::ToggleMenu(menu));
}
