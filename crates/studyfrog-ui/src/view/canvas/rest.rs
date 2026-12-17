use super::*;

/// Handles the pointer and wheel input on the canvas: zooms on scroll and finds the node under the pointer.
pub(in crate::view::canvas) fn handle_input(
    canvas: &CanvasState,
    resp: &egui::Response,
    rect: EguiRect,
    ui: &egui::Ui,
    out: &mut Vec<Msg>,
) {
    let center = (rect.center().x, rect.center().y);
    if resp.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll != 0.0 {
            let factor = (scroll * 0.002).exp();
            let cursor = resp.hover_pos().unwrap_or(rect.center());
            out.push(Msg::Canvas(CanvasMsg::ZoomAt {
                factor,
                center: (cursor.x, cursor.y),
            }));
        }
    }

    let cursor = resp.interact_pointer_pos();
    let hovered = cursor.and_then(|pos| {
        canvas.doc.nodes.iter().rev().find(|n| {
            let (sx, sy) = world_to_screen(&canvas.transform, n.x, n.y, center);
            let sw = (n.width * canvas.transform.zoom) as f32;
            let sh = (n.height * canvas.transform.zoom) as f32;
            EguiRect::from_min_size(Pos2::new(sx, sy), Vec2::new(sw, sh)).contains(pos)
        })
    });

    let hovered_id = hovered.map(|n| n.id.clone());
    if hovered_id != canvas.hovered_node {
        out.push(Msg::Canvas(CanvasMsg::Hover(hovered_id.clone())));
    }

    if resp.drag_started() {
        if let Some(target) = hovered_id {
            out.push(Msg::Canvas(CanvasMsg::DragStart(target)));
        }
    } else if resp.dragged() {
        let d = resp.drag_delta();
        if canvas.dragging.is_some() {
            out.push(Msg::Canvas(CanvasMsg::DragDelta(d.x, d.y)));
        } else {
            out.push(Msg::Canvas(CanvasMsg::Pan(d.x, d.y)));
        }
    } else if resp.drag_stopped() && canvas.dragging.is_some() {
        out.push(Msg::Canvas(CanvasMsg::DragEnd));
    }

    if resp.clicked() {
        let clicked_id = hovered.map(|n| n.id.clone());
        // While a link is being chosen, a click picks its target (or cancels it on empty canvas).
        let msg = if canvas.link_from.is_some() {
            CanvasMsg::LinkTo(clicked_id)
        } else {
            CanvasMsg::Select(clicked_id)
        };
        out.push(Msg::Canvas(msg));
    }

    if resp.double_clicked()
        && let Some(n) = hovered
    {
        out.push(Msg::Canvas(CanvasMsg::OpenPreview(n.id.clone())));
    }
}

/// What the Canvas screen shows in place of the board when the stack has no canvas yet, or its file cannot be read
/// (STORY-0256). An unreadable file is shown with its reason and is never overwritten.
pub(in crate::view::canvas) fn draw_status(
    canvas: &CanvasState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let p = palette_of(ui);
    match &canvas.status {
        CanvasStatus::Ready => {}
        CanvasStatus::Absent => home_hero::card(ui, |ui| {
            ui.label(format!(
                "{} has no canvas yet. Nothing is saved until you change the canvas.",
                status_title(&canvas.stack_path)
            ));
            ui.add_space(6.0);
            let create = ui.button("Create canvas").on_hover_text(
                "Starts an empty canvas for this stack. Nothing is saved until you change it.",
            );
            if create.clicked() {
                out.push(Msg::Canvas(CanvasMsg::Create));
            }
        }),
        CanvasStatus::Unreadable(reason) => home_hero::card(ui, |ui| {
            ui.label(
                egui::RichText::new("This canvas cannot be read, so it is not shown or changed.")
                    .color(p.danger),
            );
            ui.label(egui::RichText::new(reason).color(p.text_weak));
        }),
    }
}

/// Returns the title shown for a canvas stack, or This stack when the stack has no folder.
pub(in crate::view::canvas) fn status_title(stack: &str) -> String {
    if stack.is_empty() {
        "This stack".to_owned()
    } else {
        stack.to_owned()
    }
}
