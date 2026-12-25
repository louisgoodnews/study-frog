//! The picture of an occlusion card: its masks, and the drags and clicks that edit them.

use eframe::egui::{self, Id};
use studyfrog_md::occlusion::Occlusion;

use super::{set, unit};
use crate::msg::Msg;
use crate::occlusion_ui::{Gesture, finish, preview, start};
use crate::view::occlusion_paint::{paint_mask, picture, screen_rect};

/// The picture the masks sit on, with the drags and clicks that draw, move, resize and select them.
pub(super) fn canvas(o: &Occlusion, id: Id, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let width = ui.available_width().min(720.0);
    let Some((frame, r)) = picture(ui, &o.image, width, egui::Sense::click_and_drag()) else {
        return;
    };
    let selected = ui.data(|d| d.get_temp::<usize>(id.with("selected")));
    let gesture_id = id.with("gesture");
    let pointer = r.interact_pointer_pos().map(|p| unit(frame, p));
    let origin = ui
        .input(|i| i.pointer.press_origin())
        .map(|p| unit(frame, p));
    if let (true, Some(p)) = (r.drag_started(), origin.or(pointer)) {
        ui.data_mut(|d| d.insert_temp(gesture_id, start(&o.masks, selected, p)));
    }
    let gesture = ui.data(|d| d.get_temp::<Gesture>(gesture_id));
    for (i, m) in o.masks.iter().enumerate() {
        let moving = matches!(gesture, Some(Gesture::Move(j, ..) | Gesture::Resize(j)) if j == i);
        if !moving {
            paint_mask(ui, frame, m, (true, selected == Some(i)));
            crate::view::occlusion_paint::caption(ui, frame, m, i + 1);
        }
    }
    if let (Some(g), Some(p)) = (gesture, pointer.or(r.hover_pos().map(|p| unit(frame, p)))) {
        if let Some(rect) = preview(&o.masks, g, p) {
            let s = screen_rect(frame, rect);
            ui.painter().rect_stroke(
                s,
                2.0,
                egui::Stroke::new(2.0, crate::theme::palette_of(ui).warning),
                egui::StrokeKind::Inside,
            );
        }
        if r.drag_stopped() {
            ui.data_mut(|d| d.remove::<Gesture>(gesture_id));
            if let Some((next, i)) = finish(o, g, p) {
                ui.data_mut(|d| d.insert_temp(id.with("selected"), i));
                set(out, Some(next));
            }
        }
    }
    if let (true, Some(p)) = (r.clicked(), pointer) {
        let hit = crate::occlusion_ui::hit(&o.masks, p);
        ui.data_mut(|d| match hit {
            Some(i) => {
                d.insert_temp(id.with("selected"), i);
            }
            None => d.remove::<usize>(id.with("selected")),
        });
    }
    let name = crate::view::help::tr_count_args(
        "ui-editor-occlusion-canvas-a11y",
        "n",
        o.masks.len(),
        &[],
    );
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, name.clone()));
}
