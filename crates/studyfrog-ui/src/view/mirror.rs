//! Mirrored layout for the right-to-left languages (DEC-0086). A panel on the start side moves to the other side, and the
//! contents of each panel and page are laid out right to left: rows run from the right and the contents align to it.
//! Explicit layouts elsewhere keep their direction.

use eframe::egui::{self, Align, Layout, UiBuilder};

use crate::state::State;

/// Whether the interface is laid out right to left.
pub fn on(state: &State) -> bool {
    crate::model::ui_language::rtl(&state.lang)
}

/// The panel on the start side: the left, or the right when the interface is right to left.
pub fn start_panel(id: &str, rtl: bool) -> egui::Panel {
    if rtl {
        egui::Panel::right(id)
    } else {
        egui::Panel::left(id)
    }
}

/// The panel on the end side: the right, or the left when the interface is right to left.
pub fn end_panel(id: &str, rtl: bool) -> egui::Panel {
    if rtl {
        egui::Panel::left(id)
    } else {
        egui::Panel::right(id)
    }
}

/// A child of `ui` that lays its contents out right to left (aligned to the right), when `rtl`. Use it at the start of
/// a panel or page closure: `let mut mirrored = mirror::child(ui, rtl); let ui = mirrored.as_mut().unwrap_or(ui);`.
pub fn child(ui: &mut egui::Ui, rtl: bool) -> Option<egui::Ui> {
    rtl.then(|| {
        let rect = ui.available_rect_before_wrap();
        ui.new_child(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::top_down(Align::Max)),
        )
    })
}

/// The id under which the right-to-left flag of the frame is kept, so any view can read it from its `Ui`.
fn flag_id() -> egui::Id {
    egui::Id::NULL.with("studyfrog-mirror-rtl")
}

/// Keeps whether this frame's layout is mirrored, for [`end`] and [`start`] to read.
pub fn remember(ctx: &egui::Context, rtl: bool) {
    ctx.data_mut(|d| d.insert_temp(flag_id(), rtl));
}

/// Whether this frame's layout is mirrored.
fn mirrored(ui: &egui::Ui) -> bool {
    ui.ctx()
        .data(|d| d.get_temp::<bool>(flag_id()))
        .unwrap_or(false)
}

/// The end-aligned row: right to left, or left to right when mirrored. It replaces `Layout::right_to_left`.
pub fn end(ui: &egui::Ui, align: Align) -> Layout {
    if mirrored(ui) {
        Layout::left_to_right(align)
    } else {
        Layout::right_to_left(align)
    }
}

/// The start-aligned row: left to right, or right to left when mirrored. It replaces `Layout::left_to_right`.
pub fn start(ui: &egui::Ui, align: Align) -> Layout {
    if mirrored(ui) {
        Layout::right_to_left(align)
    } else {
        Layout::left_to_right(align)
    }
}

/// Runs `add` in a right-to-left child when `rtl`, or directly in `ui` otherwise. Unlike [`child`], the child's height
/// counts toward `ui`, so a top or bottom panel takes the height of its contents (BUG-0074).
pub fn within<R>(ui: &mut egui::Ui, rtl: bool, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    if rtl {
        ui.scope_builder(UiBuilder::new().layout(Layout::top_down(Align::Max)), add)
            .inner
    } else {
        add(ui)
    }
}
