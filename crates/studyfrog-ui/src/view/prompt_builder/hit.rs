//! What a pointer hits on the Builder canvas (EPIC-095 slice 4). Pure: positions and pointers are in world units, and the
//! canvas converts the pointer first. A port is hit before a title, so a port dot always wins.

use std::collections::BTreeMap;

use studyfrog_core::prompt_graph::{PromptGraph, ports_of};

use super::layout::{NODE_H, NODE_W, port_fraction, positions};
use crate::prompt_edit::Spot;

/// Height of the title area at the top of a node: dragging it moves the node.
pub const TITLE_H: f64 = 26.0;
/// How far from a port's dot a pointer still hits it, in world units.
pub const PORT_REACH: f64 = 10.0;

/// What a pointer hit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hit {
    /// The title area of the node at this index.
    Title(usize),
    /// A port of the node at this index: an output or an input, and its index in the kind's list.
    Port {
        /// The index of the node in the graph.
        node: usize,
        /// True for an output port, false for an input port.
        output: bool,
        /// The index of the port in the kind's list of ports.
        port: usize,
    },
}

/// The top-left corner of each node in world units: where the user moved it, else where the layout puts it.
pub fn points(graph: &PromptGraph, spots: &BTreeMap<String, Spot>) -> Vec<(f64, f64)> {
    let mut at = positions(graph);
    for (point, node) in at.iter_mut().zip(&graph.nodes) {
        if let Some(&(x, y)) = spots.get(&node.id) {
            *point = (f64::from(x), f64::from(y));
        }
    }
    at
}

/// The world position of port `port` of `count` ports, on the node whose top-left corner is `at`.
pub fn port_at(at: (f64, f64), output: bool, port: usize, count: usize) -> (f64, f64) {
    let x = if output { at.0 + NODE_W } else { at.0 };
    (x, at.1 + NODE_H * f64::from(port_fraction(port, count)))
}

/// What is under `at` in world units: the nearest port within reach, else the title of a node. The later node wins.
pub fn hit(graph: &PromptGraph, points: &[(f64, f64)], at: (f64, f64)) -> Option<Hit> {
    for (index, (node, origin)) in graph.nodes.iter().zip(points).enumerate().rev() {
        let spec = ports_of(node.kind);
        for (output, list) in [(false, spec.inputs), (true, spec.outputs)] {
            for port in 0..list.len() {
                let p = port_at(*origin, output, port, list.len());
                if (p.0 - at.0).hypot(p.1 - at.1) <= PORT_REACH {
                    return Some(Hit::Port {
                        node: index,
                        output,
                        port,
                    });
                }
            }
        }
    }
    for (index, origin) in points.iter().enumerate().rev() {
        let inside = at.0 >= origin.0
            && at.0 <= origin.0 + NODE_W
            && at.1 >= origin.1
            && at.1 <= origin.1 + TITLE_H;
        if inside {
            return Some(Hit::Title(index));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use studyfrog_core::prompt_graph::{Node, NodeKind, NodeSource};

    fn graph(kinds: &[NodeKind]) -> PromptGraph {
        let nodes = kinds
            .iter()
            .enumerate()
            .map(|(i, kind)| Node {
                id: format!("n{i}"),
                kind: *kind,
                source: NodeSource::Blank(String::new()),
            })
            .collect();
        PromptGraph {
            name: "t".into(),
            nodes,
            edges: Vec::new(),
        }
    }

    #[test]
    fn a_spot_overrides_the_layout() {
        let g = graph(&[NodeKind::Trigger]);
        let spots = BTreeMap::from([("n0".to_owned(), (5, 7))]);
        assert_eq!(points(&g, &spots), vec![(5.0, 7.0)]);
    }

    #[test]
    fn a_title_hit_is_the_title_of_that_node() {
        let g = graph(&[NodeKind::Action]);
        assert_eq!(hit(&g, &[(0.0, 0.0)], (20.0, 10.0)), Some(Hit::Title(0)));
    }

    #[test]
    fn a_point_in_the_body_hits_nothing() {
        let g = graph(&[NodeKind::Action]);
        assert_eq!(hit(&g, &[(0.0, 0.0)], (80.0, 40.0)), None);
    }

    #[test]
    fn an_output_port_is_hit_at_the_right_edge() {
        let g = graph(&[NodeKind::Trigger]);
        let (x, y) = port_at((0.0, 0.0), true, 0, 1);
        assert_eq!(
            hit(&g, &[(0.0, 0.0)], (x + 1.0, y)),
            Some(Hit::Port {
                node: 0,
                output: true,
                port: 0
            })
        );
    }
}
