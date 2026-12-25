use super::*;
use crate::model::ui_language::label_args;

/// Layout steps per drawn frame while the graph is still moving.
pub const STEPS_PER_FRAME: u32 = 2;

/// Stop simulating after this many steps even if it never fully rests.
pub const MAX_STEPS: u32 = 4000;

/// Per-node kinetic energy below which the layout counts as at rest.
pub const REST_ENERGY: f32 = 0.01;

/// Zoom limits (screen pixels per layout unit).
pub const ZOOM_RANGE: (f32, f32) = (0.02, 40.0);

/// A graph on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct GraphState {
    /// Nodes and edges.
    pub graph: LinkGraph,
    /// Positions and velocities.
    pub layout: Layout,
    /// Simulation parameters.
    pub params: Params,
    /// Seed of the current layout.
    pub seed: u64,
    /// Pan and zoom.
    pub view: View,
    /// The part of the screen the rail shows.
    pub section: crate::msg::graph::GraphSection,
    /// Screen x of each node relative to the canvas centre (written every frame).
    pub sx: Vec<f32>,
    /// Screen y of each node relative to the canvas centre.
    pub sy: Vec<f32>,
    /// Steps simulated so far.
    pub steps: u32,
    /// The layout has come to rest (or hit the step limit).
    pub settled: bool,
    /// The initial fit to the canvas has been done.
    pub fitted: bool,
    /// The node under the pointer.
    pub hovered: Option<usize>,
}

/// Builds the graph view state from a link graph, seeding its layout and keeping the section and view of the previous state.
pub(in super::super) fn graph_state(
    graph: LinkGraph,
    seed: u64,
    previous: Option<&GraphState>,
) -> GraphState {
    let params = params_default();
    let n = graph.nodes.len();
    let mut layout = layout_new(n, seed, &params);
    if let Some(old) = previous {
        carry_positions(&mut layout, &graph, old);
    }
    let view = View {
        zoom: 1.0,
        center_x: 0.0,
        center_y: 0.0,
    };
    GraphState {
        graph,
        layout,
        params,
        seed,
        view,
        section: previous.map_or_else(Default::default, |o| o.section),
        sx: vec![0.0; n],
        sy: vec![0.0; n],
        steps: 0,
        settled: n == 0,
        fitted: false,
        hovered: None,
    }
}

/// Nodes that were already on screen keep their position, so a refresh does not scramble the picture.
pub(in super::super) fn carry_positions(layout: &mut Layout, graph: &LinkGraph, old: &GraphState) {
    let index: std::collections::HashMap<Uid, usize> = old
        .graph
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.uid, i))
        .collect();
    for (i, node) in graph.nodes.iter().enumerate() {
        if let Some(&j) = index.get(&node.uid) {
            (layout.x[i], layout.y[i]) = (old.layout.x[j], old.layout.y[j]);
        }
    }
}

/// Shows `text` as an error notice in the state.
pub(in super::super) fn error_notice(state: &mut State, text: String) {
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text,
    });
}

/// Handle the graph messages, changing the state in place. A click opens the node's item; the rest are applied by [`apply`].
pub fn update(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Graph(MsgGraph::GraphClick(i)) => click(state, i),
        Msg::Graph(m) => apply(state, m),
        _ => Vec::new(),
    }
}

/// Applies one graph message to the state in place and returns its effects.
pub fn apply(state: &mut State, msg: MsgGraph) -> Vec<Effect> {
    match msg {
        MsgGraph::GraphLoaded(Ok(graph)) => {
            let unchanged = state.graph.as_ref().is_some_and(|g| g.graph == graph);
            if !unchanged {
                state.graph = Some(graph_state(graph, 1, state.graph.as_ref()));
            }
        }
        MsgGraph::GraphLoaded(Err(e)) => {
            let text = label_args(&state.lang, "ui-editor-graph-load-failed", &[("error", &e)]);
            error_notice(state, text);
        }
        MsgGraph::GraphFrame { width, height } => frame(state, width, height),
        MsgGraph::GraphPan(dx, dy) => with_graph(state, |g| pan(g, dx, dy)),
        MsgGraph::GraphZoom(factor) => with_graph(state, |g| zoom(g, factor)),
        MsgGraph::GraphHover(node) => with_graph(state, |g| g.hovered = node),
        MsgGraph::GraphRestart => with_graph(state, restart),
        MsgGraph::Section(section) => with_graph(state, |g| g.section = section),
        _ => {}
    }
    Vec::new()
}

/// Runs a change on the loaded graph when there is one, and does nothing otherwise.
pub(in super::super) fn with_graph(state: &mut State, f: impl FnOnce(&mut GraphState)) {
    if let Some(g) = state.graph.as_mut() {
        f(g);
    }
}
