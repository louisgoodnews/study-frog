//! Unit tests of the prompt graph's ids and library references.

use std::collections::BTreeMap;

use super::prompt_graph::{graph, node};
use crate::prompt_graph::validate::{check_library_refs, validate_structure};
use crate::prompt_graph::{GraphError, Node, NodeKind, NodeSource};

#[test]
fn ids_must_be_present_and_unique() {
    let dup = graph(
        vec![node("a", NodeKind::Trigger), node("a", NodeKind::Trigger)],
        vec![],
    );
    assert_eq!(
        validate_structure(&dup),
        Err(GraphError::DuplicateId("a".to_owned()))
    );
    let empty = graph(vec![node("", NodeKind::Trigger)], vec![]);
    assert_eq!(validate_structure(&empty), Err(GraphError::EmptyId));
}

#[test]
fn library_nodes_must_name_a_known_prompt() {
    let g = graph(
        vec![Node {
            id: "t".to_owned(),
            kind: NodeKind::Trigger,
            source: NodeSource::Library {
                id: "flashcards".to_owned(),
                picks: BTreeMap::new(),
            },
            position: None,
        }],
        vec![],
    );
    assert_eq!(check_library_refs(&g, |id| id == "flashcards"), Ok(()));
    assert_eq!(
        check_library_refs(&g, |_| false),
        Err(GraphError::UnknownLibraryPrompt("flashcards".to_owned()))
    );
}

#[test]
fn blank_nodes_are_not_checked_against_the_library() {
    let g = graph(vec![node("t", NodeKind::Trigger)], vec![]);
    assert_eq!(check_library_refs(&g, |_| false), Ok(()));
}
