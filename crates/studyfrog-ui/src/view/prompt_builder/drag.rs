//! What a drag on the Builder canvas does, and the edit message it ends with (EPIC-095 slice 4). Pure: positions are in
//! world units. Nothing changes in the graph until the drag ends.

use studyfrog_core::prompt_graph::PromptGraph;

use super::hit::Hit;
use crate::prompt_edit::{EditMsg, Spot};

/// A drag in progress: the pan, a node being moved, or a connection being drawn from an output port.
#[derive(Debug, Clone, PartialEq)]
pub enum Drag {
    /// Nothing is being dragged.
    Idle,
    /// The canvas is panned.
    Pan,
    /// A node is moved from `origin` by `delta` world units.
    Move {
        /// The id of the node.
        id: String,
        /// Where the node was when the drag started.
        origin: (f64, f64),
        /// How far the pointer has moved, in world units.
        delta: (f64, f64),
    },
    /// A connection is drawn from output port `from.1` of node `from.0`.
    Link {
        /// The output port: node id and port index.
        from: (String, usize),
    },
}

/// The drag that a press starts, given what the press hit. A press on empty space pans; an input port does nothing.
pub fn start(graph: &PromptGraph, press: Option<Hit>, points: &[(f64, f64)]) -> Drag {
    match press {
        None => Drag::Pan,
        Some(Hit::Title(i)) => Drag::Move {
            id: graph.nodes[i].id.clone(),
            origin: points[i],
            delta: (0.0, 0.0),
        },
        Some(Hit::Port {
            node,
            output: true,
            port,
        }) => Drag::Link {
            from: (graph.nodes[node].id.clone(), port),
        },
        Some(Hit::Port { .. }) => Drag::Idle,
    }
}

/// Adds a pointer move of `(dx, dy)` screen points to a node drag, at this zoom. Other drags are not changed here.
pub fn track(drag: &mut Drag, dx: f32, dy: f32, zoom: f64) {
    if let Drag::Move { delta, .. } = drag {
        delta.0 += f64::from(dx) / zoom;
        delta.1 += f64::from(dy) / zoom;
    }
}

/// The message a drag ends with: a move when a node was dragged, a connection when a link ends on an input port.
/// `release` is what the pointer is over when the drag ends.
pub fn finish(graph: &PromptGraph, drag: &Drag, release: Option<Hit>) -> Option<EditMsg> {
    match (drag, release) {
        (Drag::Move { id, origin, delta }, _) if *delta != (0.0, 0.0) => Some(EditMsg::Move {
            id: id.clone(),
            to: spot((origin.0 + delta.0, origin.1 + delta.1)),
        }),
        (
            Drag::Link { from },
            Some(Hit::Port {
                node,
                output: false,
                port,
            }),
        ) => Some(EditMsg::Connect {
            from: from.clone(),
            to: (graph.nodes[node].id.clone(), port),
        }),
        _ => None,
    }
}

/// The whole-unit spot nearest to a world position.
fn spot(p: (f64, f64)) -> Spot {
    (p.0.round() as i32, p.1.round() as i32)
}
