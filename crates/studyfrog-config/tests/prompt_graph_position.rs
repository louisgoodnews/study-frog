//! Tests of the optional node position in the prompt graph file (DEC-0114): an old file without positions still loads, a
//! file with positions round-trips, and a position needs both coordinates.

use studyfrog_config::prompt_graph::{parse_prompt_graph, render_prompt_graph};
use studyfrog_core::prompt_graph::{Node, NodeKind, NodeSource, PromptGraph};

/// A graph file as saved before node positions existed: no `x` or `y` on any node.
const OLD_FILE: &str = "name = \"Old\"\n\n[[node]]\nid = \"a\"\nkind = \"action\"\ntext = \"hi\"\n";

/// A graph with two blank nodes, the first placed at (120, -40) and the second at the origin.
fn placed() -> PromptGraph {
    let node = |id: &str, position| Node {
        id: id.to_owned(),
        kind: NodeKind::Action,
        source: NodeSource::Blank("hi".to_owned()),
        position,
    };
    PromptGraph {
        name: "Placed".to_owned(),
        nodes: vec![node("a", Some((120, -40))), node("b", Some((0, 0)))],
        edges: Vec::new(),
    }
}

#[test]
fn an_old_file_loads_without_positions() {
    let graph = parse_prompt_graph(OLD_FILE).expect("parses");
    assert_eq!(graph.nodes[0].position, None);
}

#[test]
fn an_old_file_round_trips_without_positions() {
    let graph = parse_prompt_graph(OLD_FILE).expect("parses");
    let text = render_prompt_graph(&graph).expect("renders");
    assert!(
        !text
            .lines()
            .any(|l| l.starts_with("x =") || l.starts_with("y =")),
        "{text}"
    );
    assert_eq!(parse_prompt_graph(&text), Ok(graph));
}

#[test]
fn positions_are_written_as_x_and_y_and_round_trip() {
    let graph = placed();
    let text = render_prompt_graph(&graph).expect("renders");
    assert!(text.contains("x = 120"), "{text}");
    assert!(text.contains("y = -40"), "{text}");
    assert_eq!(parse_prompt_graph(&text), Ok(graph));
}

#[test]
fn a_position_with_only_one_coordinate_is_an_error() {
    let text = "name = \"x\"\n\n[[node]]\nid = \"a\"\nkind = \"action\"\ntext = \"hi\"\nx = 5\n";
    assert!(parse_prompt_graph(text).is_err());
}
