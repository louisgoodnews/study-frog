use super::*;

#[test]
pub(super) fn expanded_macro_library_works() {
    let check = |input: &str, expected: &str| {
        let (range, e) =
            macro_before(input, input.len()).unwrap_or_else(|| panic!("failed {input}"));
        assert_eq!(e.text, expected);
        assert_eq!(range, (0, input.len()));
    };
    check("{rule}", "---");
    check("{header:2}", "## Header");
    check("{arrow_right}", "->");
    check("{arrow_left}", "<-");
    check(
        "{hide}",
        "<details><summary>Reveal</summary>Hidden answer</details>",
    );
    check("{panel}", "> [!NOTE]\n> Note content");
    check("{link}", "[Link text](url)");
    check("{bold:term}", "**term**");
    check("{italic:note}", "*note*");
}

pub(super) const NOTE: &str =
    "---\nid: 0000000000000000000000000A\nkind: note\ntitle: Alpha\n---\nstart\n";

pub(super) fn editing() -> studyfrog_ui::model::Model {
    let mut m = open_model();
    let doc = studyfrog_md::parse::parse_doc(NOTE).unwrap();
    let loaded = studyfrog_service::document::LoadedDoc {
        path: "s/alpha.md".into(),
        doc,
        hash: 1,
    };
    apply(
        &mut m,
        Msg::Editor(MsgEditor::DocumentLoaded(Uid(0xA), Ok(loaded))),
    );
    assert_eq!(m.state.screen, Screen::Editor);
    m
}

pub(super) fn body(h: &egui_kittest::Harness<'_, common::views::App>) -> String {
    h.state().0.state.editor.as_ref().unwrap().form.fields[0]
        .text
        .clone()
}

#[test]
pub(super) fn typing_the_closing_brace_in_the_editor_expands_the_macro_but_pasting_does_not() {
    let mut h = harness(editing());
    h.run_steps(2);
    h.get_by_label("Body").focus();
    h.run_steps(2);
    h.get_by_label("Body").type_text("{toc");
    h.run_steps(2);
    assert!(body(&h).ends_with("{toc"), "{:?}", body(&h));
    h.get_by_label("Body").type_text("}");
    h.run_steps(3);
    assert!(
        body(&h).contains("[TOC]") && !body(&h).contains("{toc}"),
        "{:?}",
        body(&h)
    );

    h.get_by_label("Body").type_text("\n{quote}");
    h.run_steps(3);
    assert!(
        body(&h).contains("{quote}"),
        "a pasted macro is left alone: {:?}",
        body(&h)
    );
    assert!(h.query_by_label("Macros for Body").is_some());
    assert_all_named(&h, "editor with macros");
}
