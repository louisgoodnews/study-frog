//! Interactive 2D spatial FrogCanvas view with pan, zoom, dragging, and culling.
//!
//! Follows Invariant P1: zero inherent impl blocks; logic in free functions.
mod rest;
use rest::*;

use std::collections::HashMap;

use eframe::egui::{self, Pos2, Rect as EguiRect, Sense, Stroke, StrokeKind, Vec2};
use studyfrog_graph::quadtree::new_rect;

use crate::canvas_types::{CanvasMsg, CanvasState, CanvasStatus, screen_to_world, world_to_screen};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::style::{CARD_RADIUS, style_of};
use crate::theme::{palette_of, tint};
use crate::view::canvas_edge::draw_edge;
use crate::view::canvas_header;
use crate::view::canvas_paint::{
    build_node_quadtree, cull_visible_nodes, paint_frame, paint_grid, paint_node,
};
use crate::view::canvas_preview::draw_preview;
use crate::view::home_hero;

/// Headline and zoom toolbar, interactive 2D canvas in a card-edged frame, and card preview popovers.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let Some(canvas) = &state.canvas else {
        canvas_header::draw_empty(ui);
        return;
    };

    canvas_header::draw(canvas, ui, out);
    ui.add_space(4.0);
    if canvas.status != CanvasStatus::Ready {
        draw_status(canvas, ui, out);
        return;
    }

    let height = (ui.available_height() - 20.0).max(250.0);
    let size = egui::vec2(ui.available_width(), height);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());

    handle_input(canvas, &resp, rect, ui, out);

    let painter = ui.painter_at(rect);
    let s = style_of(&p);
    painter.rect_filled(rect, CARD_RADIUS, p.background);
    painter.rect_stroke(
        rect,
        CARD_RADIUS,
        Stroke::new(1.0, s.card_edge),
        StrokeKind::Inside,
    );

    paint_grid(&painter, &canvas.transform, rect, tint(p.border, 70));

    let center = (rect.center().x, rect.center().y);
    for frame in &canvas.doc.frames {
        paint_frame(&painter, frame, &canvas.transform, center, &p);
    }

    let (min_wx, min_wy) = screen_to_world(&canvas.transform, rect.min.x, rect.min.y, center);
    let (max_wx, max_wy) = screen_to_world(&canvas.transform, rect.max.x, rect.max.y, center);
    let view_rect = new_rect(
        min_wx,
        min_wy,
        (max_wx - min_wx).abs(),
        (max_wy - min_wy).abs(),
    );

    let tree = build_node_quadtree(&canvas.doc.nodes);
    let visible_nodes = cull_visible_nodes(&tree, &canvas.doc.nodes, &view_rect);

    let mut screen_rects = HashMap::new();
    for node in &canvas.doc.nodes {
        let (sx, sy) = world_to_screen(&canvas.transform, node.x, node.y, center);
        let sw = (node.width * canvas.transform.zoom) as f32;
        let sh = (node.height * canvas.transform.zoom) as f32;
        screen_rects.insert(
            &node.id,
            EguiRect::from_min_size(Pos2::new(sx, sy), Vec2::new(sw, sh)),
        );
    }

    for edge in &canvas.doc.edges {
        if let (Some(&from_r), Some(&to_r)) =
            (screen_rects.get(&edge.from), screen_rects.get(&edge.to))
        {
            let edge_color = p.text_weak;
            draw_edge(&painter, edge, from_r, to_r, edge_color, p.surface);
        }
    }

    for node in visible_nodes {
        let sel = canvas.selected_node.as_deref() == Some(&node.id);
        let hov = canvas.hovered_node.as_deref() == Some(&node.id);
        paint_node(&painter, node, &canvas.transform, center, (sel, hov), &p);
    }

    if let Some(preview) = &canvas.preview {
        draw_preview(ui.ctx(), preview, out);
    }
}
