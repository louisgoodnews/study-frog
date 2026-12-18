use super::*;

#[test]
pub(super) fn a_refresh_keeps_known_positions_and_ignores_an_identical_graph() {
    let mut m = loaded(chain(6));
    for _ in 0..50 {
        frame(&mut m);
    }
    let old = m.state.graph.clone().unwrap();
    apply(&mut m, Msg::Graph(MsgGraph::GraphLoaded(Ok(chain(6)))));
    assert_eq!(
        m.state.graph.as_ref().unwrap(),
        &old,
        "an identical graph changes nothing"
    );

    apply(&mut m, Msg::Graph(MsgGraph::GraphLoaded(Ok(chain(7)))));
    let g = m.state.graph.as_ref().unwrap();
    assert_eq!(g.graph.nodes.len(), 7);
    for i in 0..6 {
        assert_eq!(
            (g.layout.x[i], g.layout.y[i]),
            (old.layout.x[i], old.layout.y[i]),
            "node {i} kept its place"
        );
    }
    assert!(!g.settled, "the new node needs to find its place");
}

#[test]
pub(super) fn an_empty_graph_is_at_rest_and_a_failure_is_reported() {
    let mut m = loaded(LinkGraph::default());
    assert!(m.state.graph.as_ref().unwrap().settled);
    frame(&mut m);
    apply(&mut m, Msg::Graph(MsgGraph::GraphLoaded(Err("db".into()))));
    assert!(m.state.notice.as_ref().unwrap().text.contains("db"));
}
