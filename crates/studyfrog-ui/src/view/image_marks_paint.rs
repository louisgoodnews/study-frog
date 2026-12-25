//! Canvas and stroke painting for picture annotation mode (EPIC-094 slice 4).

use eframe::egui::{self, Color32, FontId, Key, Rect, Role, Sense, Stroke, WidgetInfo, vec2};
use studyfrog_service::image_marks::{Mark, Point};

use crate::image_marks_ui::{
    AnnotateEdit, MarkTool, make_drag_mark, make_text_mark, to_normalized, to_screen,
};
use crate::model::ui_language::{LangState, label};
use crate::msg::{Msg, MsgImport};
use crate::theme::palette_of;
use crate::typo::{Tier, font};
use crate::view::image::vault_texture;

/// Returns the deterministic widget id of the picture annotation canvas.
pub(crate) fn canvas_id() -> egui::Id {
    egui::Id::unique("studyfrog-annotate-canvas")
}

/// Renders the picture canvas, existing marks, active draft, and pointer/keyboard input.
pub(crate) fn canvas(lang: &LangState, ui: &mut egui::Ui, edit: &AnnotateEdit, out: &mut Vec<Msg>) {
    let sized = match vault_texture(ui, &edit.path) {
        Ok(tex) => tex,
        Err(msg) => {
            ui.weak(msg);
            return;
        }
    };
    let size = fit_rect(sized.size, vec2(480.0, 300.0));
    let (_, rect) = ui.allocate_space(size);
    let response = ui.interact(rect, canvas_id(), Sense::click_and_drag());
    let a11y = label(lang, "picture-annotate");
    response
        .clone()
        .widget_info(|| WidgetInfo::labeled(Role::Canvas, true, a11y.as_ref()));
    egui::Image::new(sized).paint_at(ui, rect);
    let painter = ui.painter_at(rect);
    let color = palette_of(ui).danger;
    let body_font = font(ui, Tier::Body);
    for mark in &edit.marks {
        paint_mark(&painter, rect, mark, color, &body_font);
    }
    if let (Some(from), Some(pos)) = (edit.draft_start, ui.input(|i| i.pointer.interact_pos()))
        && let Some(to) = to_normalized(pos, rect)
        && let Some(draft) = make_drag_mark(edit.tool, from, to)
    {
        paint_mark(&painter, rect, &draft, color, &body_font);
    }
    handle_pointer(rect, &response, edit, out);
    handle_keyboard(ui, response.has_focus(), edit, out);
}

/// Scales `src` proportionally into `max` without upscaling beyond `max`.
fn fit_rect(src: egui::Vec2, max: egui::Vec2) -> egui::Vec2 {
    if src.x <= 0.0 || src.y <= 0.0 {
        return vec2(120.0, 90.0);
    }
    src * (max.x / src.x).min(max.y / src.y).min(1.0)
}

/// Handles drag creation for box/arrow tools and click placement for text labels.
fn handle_pointer(rect: Rect, response: &egui::Response, edit: &AnnotateEdit, out: &mut Vec<Msg>) {
    if edit.tool == MarkTool::Text {
        if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
            && let Some(at) = to_normalized(pos, rect)
            && let Some(mark) = make_text_mark(at, &edit.label_text)
        {
            out.push(Msg::Import(MsgImport::AnnotateAdd(mark)));
        }
        return;
    }
    if response.drag_started()
        && let Some(pos) = response.interact_pointer_pos()
    {
        out.push(Msg::Import(MsgImport::AnnotateDraft(to_normalized(
            pos, rect,
        ))));
    }
    if response.drag_stopped()
        && let Some(from) = edit.draft_start
    {
        let added = response
            .interact_pointer_pos()
            .and_then(|pos| to_normalized(pos, rect))
            .and_then(|to| make_drag_mark(edit.tool, from, to));
        match added {
            Some(mark) => out.push(Msg::Import(MsgImport::AnnotateAdd(mark))),
            None => out.push(Msg::Import(MsgImport::AnnotateDraft(None))),
        }
    }
}

/// Places a centered mark from the keyboard when the annotation canvas is focused.
fn handle_keyboard(ui: &egui::Ui, focused: bool, edit: &AnnotateEdit, out: &mut Vec<Msg>) {
    if !focused || !ui.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Space)) {
        return;
    }
    let (p0, p1) = (Point { x: 0.25, y: 0.25 }, Point { x: 0.75, y: 0.75 });
    let mark = match edit.tool {
        MarkTool::Box | MarkTool::Arrow => make_drag_mark(edit.tool, p0, p1),
        MarkTool::Text => make_text_mark(p0, &edit.label_text),
    };
    if let Some(mark) = mark {
        out.push(Msg::Import(MsgImport::AnnotateAdd(mark)));
    }
}

/// Paints a single annotation mark inside `shown`.
fn paint_mark(painter: &egui::Painter, shown: Rect, mark: &Mark, color: Color32, font: &FontId) {
    let stroke = Stroke::new(2.0, color);
    match mark {
        Mark::Box { from, to } => {
            let r = Rect::from_two_pos(to_screen(*from, shown), to_screen(*to, shown));
            painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Inside);
        }
        Mark::Arrow { from, to } => paint_arrow(painter, shown, (*from, *to), stroke),
        Mark::Text { at, text } => {
            painter.text(
                to_screen(*at, shown),
                egui::Align2::LEFT_TOP,
                text,
                font.clone(),
                color,
            );
        }
    }
}

/// Paints a line segment and arrowhead between normalized points `from` and `to`.
fn paint_arrow(painter: &egui::Painter, shown: Rect, (from, to): (Point, Point), stroke: Stroke) {
    let (a, b) = (to_screen(from, shown), to_screen(to, shown));
    painter.line_segment([a, b], stroke);
    let dir = a - b;
    let len = dir.length();
    if len <= 1.0 {
        return;
    }
    let u = dir / len;
    let tip_back = u * 10.0;
    let perp = vec2(-u.y, u.x) * 5.0;
    painter.line_segment([b, b + tip_back + perp], stroke);
    painter.line_segment([b, b + tip_back - perp], stroke);
}
