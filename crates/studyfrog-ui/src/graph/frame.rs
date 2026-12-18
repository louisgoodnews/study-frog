use super::*;

/// Fits the view on the first frame with a size, advances the layout while it is unsettled, and projects the node positions to the screen.
pub(in super::super) fn frame(state: &mut State, width: f32, height: f32) {
    with_graph(state, |g| {
        if !g.fitted && width > 0.0 && height > 0.0 {
            g.view = view_fit(&g.layout, width, height);
            g.fitted = true;
        }
        if !g.settled {
            advance(g);
        }
        project(&g.layout, &g.view, 0.0, 0.0, &mut g.sx, &mut g.sy);
    });
}

/// Runs a batch of layout steps and marks the layout settled once the energy per node is low enough or the step limit is reached.
pub(in super::super) fn advance(g: &mut GraphState) {
    let mut energy = f32::MAX;
    for _ in 0..STEPS_PER_FRAME {
        energy = layout_step(&mut g.layout, &g.graph.edges, &g.params);
        g.steps += 1;
    }
    let per_node = energy / g.graph.nodes.len().max(1) as f32;
    g.settled = per_node < REST_ENERGY || g.steps >= MAX_STEPS;
}

/// Moves the view centre by a screen distance, scaled by the zoom.
pub(in super::super) fn pan(g: &mut GraphState, dx: f32, dy: f32) {
    g.view.center_x -= dx / g.view.zoom;
    g.view.center_y -= dy / g.view.zoom;
}

/// Multiplies the zoom by a factor and keeps it within the zoom range.
pub(in super::super) fn zoom(g: &mut GraphState, factor: f32) {
    g.view.zoom = (g.view.zoom * factor).clamp(ZOOM_RANGE.0, ZOOM_RANGE.1);
}

/// Rebuilds the layout of the same graph with a new seed and keeps the current view.
pub(in super::super) fn restart(g: &mut GraphState) {
    let fresh = graph_state(g.graph.clone(), g.seed.wrapping_add(1), None);
    let view = g.view;
    *g = GraphState {
        view,
        fitted: g.fitted,
        ..fresh
    };
}

/// Handles a click on the node at an index and returns the effects it causes.
pub(in super::super) fn click(state: &mut State, index: usize) -> Vec<Effect> {
    let uid = state
        .graph
        .as_ref()
        .and_then(|g| g.graph.nodes.get(index))
        .map(|n| n.uid);
    match uid {
        Some(uid) => crate::editor::update(state, Msg::Browse(MsgBrowse::OpenItem(uid))),
        None => Vec::new(),
    }
}
