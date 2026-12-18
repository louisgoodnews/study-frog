use super::*;

#[test]
pub(super) fn list_markers_in_the_preview_are_level_with_their_text() {
    use studyfrog_service::help::{PageRef, UserPage};
    use studyfrog_ui::help_types::HelpMsg;
    let mut m = open_model();
    m.state.toasts.clear();
    let page = UserPage {
        file: "Lists".into(),
        text: "# Lists\n\n- first bullet\n- second bullet\n\n1. first number\n2. second number\n"
            .into(),
    };
    apply(&mut m, Msg::Help(HelpMsg::ForScreen));
    apply(&mut m, Msg::Help(HelpMsg::Loaded(Ok(vec![page]))));
    apply(
        &mut m,
        Msg::Help(HelpMsg::Open(PageRef::User("Lists".into()))),
    );
    let mut h = harness(m);
    h.run_steps(5);
    let centre = |label: &str| {
        let b = h
            .get_by_label(label)
            .accesskit_node()
            .bounding_box()
            .unwrap();
        (b.y0 + b.y1) / 2.0
    };
    let bullets: Vec<f64> = h
        .query_all_by_label("•")
        .map(|n| {
            let b = n.accesskit_node().bounding_box().unwrap();
            (b.y0 + b.y1) / 2.0
        })
        .collect();
    assert_eq!(bullets.len(), 2);
    for (marker, text) in bullets.iter().zip(["first bullet", "second bullet"]) {
        assert!(
            (marker - centre(text)).abs() < 2.0,
            "bullet {marker} text {}",
            centre(text)
        );
    }
    for (marker, text) in [("1.", "first number"), ("2.", "second number")] {
        assert!(
            (centre(marker) - centre(text)).abs() < 2.0,
            "{marker} {} vs {}",
            centre(marker),
            centre(text)
        );
    }
}
