use super::*;

pub(super) const NOTE: &str = "\
---
id: 0000000000000000000000000A
kind: note
title: Alpha
---
# Heading

Content.
";

pub(super) const STACK: &str = "\
---
id: 00000000000000000000000001
kind: stack
title: French
---
# French Stack
";

pub(super) fn editing_note() -> Model {
    let mut m = open_model();
    let doc = parse_doc(NOTE).unwrap();
    apply(
        &mut m,
        Msg::Editor(MsgEditor::DocumentLoaded(
            Uid(0xA),
            Ok(LoadedDoc {
                path: "french/alpha.md".into(),
                doc,
                hash: 1,
            }),
        )),
    );
    assert_eq!(m.state.screen, Screen::Editor);
    m
}

pub(super) fn editing_stack() -> Model {
    let mut m = open_model();
    let doc = parse_doc(STACK).unwrap();
    apply(
        &mut m,
        Msg::Editor(MsgEditor::DocumentLoaded(
            Uid(0x1),
            Ok(LoadedDoc {
                path: "french/_stack.md".into(),
                doc,
                hash: 2,
            }),
        )),
    );
    assert_eq!(m.state.screen, Screen::Editor);
    m
}

#[test]
pub(super) fn notebook_tabs_switching_for_content_items() {
    let mut h = harness(editing_note());
    h.run_steps(2);

    for tab in ["Properties", "Relations", "Learning"] {
        assert!(h.query_by_label(tab).is_some(), "missing tab {tab}");
    }
    assert!(
        h.query_by_label("Schedule").is_none(),
        "Schedule tab should only be for stacks"
    );

    assert!(h.query_by_label("Kind").is_some());
    assert!(h.query_by_label("Tags (comma separated)").is_some());

    h.get_by_label("Relations").click();
    h.run_steps(2);
    assert!(h.query_by_label("Links to").is_some());

    h.get_by_label("Learning").click();
    h.run_steps(2);
    assert!(h.query_by_label("Familiarity").is_some());

    h.get_by_label("Properties").click();
    h.run_steps(2);
    assert!(h.query_by_label("Tags (comma separated)").is_some());
}

#[test]
pub(super) fn mutable_fields_in_properties_tab() {
    let mut h = harness(editing_note());
    h.run_steps(2);

    h.get_by_label("Tags (comma separated)").focus();
    h.get_by_label("Tags (comma separated)")
        .type_text("grammar, verbs");
    h.run_steps(2);
    let tags = &h.state().0.state.editor.as_ref().unwrap().form.tags;
    assert_eq!(tags, "grammar, verbs");

    h.get_by_label("Priority: high").click();
    h.run_steps(2);
    assert_eq!(
        h.state().0.state.editor.as_ref().unwrap().form.priority,
        Some(Priority::High)
    );

    h.get_by_label("Difficulty: easy").click();
    h.run_steps(2);
    assert_eq!(
        h.state().0.state.editor.as_ref().unwrap().form.difficulty,
        Some(Difficulty::Easy)
    );
}
