use super::*;

/// Advances canvas state in response to a CanvasMsg.
pub fn update_canvas(canvas: &mut CanvasState, msg: CanvasMsg) {
    match msg {
        CanvasMsg::Pan(dx, dy) => apply_pan(&mut canvas.transform, dx, dy),
        CanvasMsg::Zoom(factor) => apply_zoom(&mut canvas.transform, factor),
        CanvasMsg::ZoomAt { factor, center } => {
            apply_zoom_at(&mut canvas.transform, factor, center, center);
        }
        CanvasMsg::ResetView => {
            canvas.transform = crate::canvas_types::default_canvas_transform();
        }
        CanvasMsg::DragStart(id) => start_drag(canvas, id),
        CanvasMsg::DragDelta(dx, dy) => move_dragged_node(canvas, dx, dy),
        CanvasMsg::DragEnd => end_drag(canvas),
        CanvasMsg::Select(id) => canvas.selected_node = id,
        CanvasMsg::Hover(id) => canvas.hovered_node = id,
        CanvasMsg::OpenPreview(id) => open_node_preview(canvas, &id),
        CanvasMsg::ClosePreview => canvas.preview = None,
        CanvasMsg::SetDoc(doc) => {
            canvas.doc = doc;
            canvas.dirty = false;
        }
        CanvasMsg::Create => {
            if canvas.status == CanvasStatus::Absent {
                canvas.status = CanvasStatus::Ready;
            }
        }
        // Loading and saving replace or confirm the whole canvas; `update` handles them, and so do the edits
        // (`edit::apply`).
        CanvasMsg::Loaded { .. }
        | CanvasMsg::Saved { .. }
        | CanvasMsg::AddNote
        | CanvasMsg::RemoveSelected
        | CanvasMsg::LinkStart
        | CanvasMsg::LinkTo(_) => {}
    }
}

/// Pure top-level update step for `Msg::Canvas`. Loading, saving and ending a drag can need effects; the rest only
/// changes the open canvas.
pub fn update(state: &mut State, msg: CanvasMsg) -> Vec<Effect> {
    match msg {
        CanvasMsg::Loaded { stack, result } => flow::loaded(state, stack, result),
        CanvasMsg::Saved { stack, result } => flow::saved(state, &stack, result),
        CanvasMsg::DragEnd => flow::drag_end(state),
        edit_msg if edit::is_edit_msg(&edit_msg) => {
            let done = state
                .canvas
                .as_mut()
                .is_some_and(|c| edit::apply(c, &edit_msg));
            if done {
                flow::edited(state)
            } else {
                Vec::new()
            }
        }
        other => {
            if let Some(canvas) = &mut state.canvas {
                update_canvas(canvas, other);
            }
            Vec::new()
        }
    }
}
